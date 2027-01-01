// SPDX-License-Identifier: GPL-3.0-or-later
// Provider-neutral timed lyric data. All positions are relative to the media
// timeline; this module does not retrieve lyrics or alter the playback clock.
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    ops::Range,
    sync::Arc,
    time::Duration,
};

const MAX_TIMING_BYTES: usize = 4 * 1024 * 1024;
const MAX_LINES: usize = 16_384;
const MAX_SPANS: usize = 65_536;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TimingGranularity {
    #[default]
    None,
    Line,
    /// Timed text fragments when the source does not distinguish words
    /// from syllables (including Dux's generic w field and enhanced LRC).
    Segment,
    Word,
    Syllable,
}

impl TimingGranularity {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Line => "line",
            Self::Segment => "segment",
            Self::Word => "word",
            Self::Syllable => "syllable",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Line => 1,
            Self::Segment => 2,
            Self::Word => 3,
            Self::Syllable => 4,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct LyricsAttribution {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub contributor: String,
    #[serde(default)]
    pub contributor_url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct LyricsVoice {
    #[serde(default)]
    pub name: String,
    #[serde(default, rename = "type")]
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedLyricSpan {
    /// UTF-8 byte range into the owning line's text, always on char boundaries.
    pub text_range: Range<usize>,
    pub start: Duration,
    /// None means that no trustworthy endpoint was supplied.
    pub end: Option<Duration>,
    pub granularity: TimingGranularity,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimedLyricLine {
    pub text: String,
    pub start: Duration,
    pub end: Option<Duration>,
    pub spans: Vec<TimedLyricSpan>,
    pub background: bool,
    pub voice: Option<String>,
    pub group: Option<u64>,
}

impl TimedLyricLine {
    pub fn is_break(&self) -> bool { self.text.trim().is_empty() }

    pub fn span_text(&self, span: &TimedLyricSpan) -> Option<&str> {
        self.text.get(span.text_range.clone())
    }

    fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            .saturating_add(self.text.capacity())
            .saturating_add(self.voice.as_ref().map_or(0, String::capacity))
            .saturating_add(self.spans.capacity().saturating_mul(std::mem::size_of::<TimedLyricSpan>()))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimedLyrics {
    pub source: String,
    pub upstream_source: Option<String>,
    pub attribution: LyricsAttribution,
    /// Optional provider-reported recording ID. Never guessed.
    pub isrc: Option<String>,
    pub instrumental: bool,
    /// Highest verified timing precision present in validated segments.
    pub granularity: TimingGranularity,
    /// Original LRC file offset, applied during parsing only.
    pub source_offset_ms: i64,
    pub lines: Vec<TimedLyricLine>,
    pub voices: BTreeMap<String, LyricsVoice>,
}

impl TimedLyrics {
    pub fn estimated_bytes(&self) -> usize {
        let attrs = &self.attribution;
        let attr_bytes = [&attrs.name, &attrs.url, &attrs.text, &attrs.contributor, &attrs.contributor_url]
            .iter().map(|s| s.capacity()).sum::<usize>();
        let voice_bytes = self.voices.iter().map(|(id, v)|
            id.capacity() + v.name.capacity() + v.kind.capacity() + std::mem::size_of::<LyricsVoice>() + 96
        ).sum::<usize>();
        std::mem::size_of::<Self>()
            .saturating_add(self.source.capacity())
            .saturating_add(self.upstream_source.as_ref().map_or(0, String::capacity))
            .saturating_add(self.isrc.as_ref().map_or(0, String::capacity))
            .saturating_add(attr_bytes).saturating_add(voice_bytes)
            .saturating_add(self.lines.iter().map(TimedLyricLine::estimated_bytes).sum::<usize>())
            .saturating_add(self.lines.capacity().saturating_sub(self.lines.len()).saturating_mul(std::mem::size_of::<TimedLyricLine>()))
    }

    pub(super) fn validated(mut self, limit: Duration) -> Option<Self> {
        if self.instrumental {
            self.lines.clear();
            self.voices.clear();
            self.granularity = TimingGranularity::None;
            return (self.estimated_bytes() <= MAX_TIMING_BYTES).then_some(self);
        }
        if self.lines.len() > MAX_LINES { return None; }
        self.lines.retain_mut(|line| {
            if line.start > limit { return false; }
            line.end = line.end.filter(|end| *end > line.start && *end <= limit);
            let line_limit = line.end.unwrap_or(limit);
            let mut last_byte = 0;
            let mut last_time = line.start;
            line.spans.retain_mut(|span| {
                let valid_range = span.text_range.start >= last_byte
                    && span.text_range.start < span.text_range.end
                    && line.text.get(span.text_range.clone()).is_some_and(|text| !text.trim().is_empty());
                if !valid_range || span.start < last_time || span.start > line_limit {
                    return false;
                }
                span.end = span.end.filter(|end| *end > span.start && *end <= line_limit);
                last_byte = span.text_range.end;
                last_time = span.start;
                true
            });
            true
        });
        // Preserve real line and stanza-break ordering. A real lyric wins
        // over a simultaneous blank marker; ties between real lines remain
        // stable, including separate vocal parts.
        self.lines.sort_by_key(|line| (line.start, !line.is_break()));
        if !self.lines.iter().any(|line| !line.background && !line.is_break()) {
            return None;
        }
        let count = self.lines.iter().map(|line| line.spans.len()).sum::<usize>();
        if count > MAX_SPANS || self.estimated_bytes() > MAX_TIMING_BYTES { return None; }
        self.granularity = self.lines.iter().flat_map(|line| &line.spans)
            .map(|span| span.granularity).max_by_key(|g| g.rank())
            .unwrap_or(TimingGranularity::Line);
        Some(self)
    }
}

/// Keep independent source timelines: never transplant spans from another
/// provider onto the primary provider's text or line indices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedLyricsSnapshot {
    pub primary: Arc<TimedLyrics>,
    pub alternate: Option<Arc<TimedLyrics>>,
}

impl TimedLyricsSnapshot {
    pub(super) fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            .saturating_add(self.primary.estimated_bytes())
            .saturating_add(self.alternate.as_ref().map_or(0, |other| other.estimated_bytes()))
    }
}

pub(super) fn millis(value: Option<i64>) -> Option<Duration> {
    Some(Duration::from_millis(u64::try_from(value?).ok()?))
}

pub(super) fn seconds(value: Option<f64>) -> Option<Duration> {
    Duration::try_from_secs_f64(value?).ok()
}

/// Match fragments in order against the provider's actual line text. Spaces
/// between LRCMUX words may be omitted in the word array; do not guess a
/// placement across non-whitespace text, or split UTF-8 sequences. Return
/// no spans if the supplied text does not align to the line.
pub(super) fn aligned_spans(
    text: &str,
    fragments: impl IntoIterator<Item = (String, Option<Duration>, Option<Duration>)>,
    granularity: TimingGranularity,
) -> Vec<TimedLyricSpan> {
    let mut spans = Vec::new();
    let mut cursor = 0;
    for (fragment, start, end) in fragments {
        if fragment.is_empty() { continue; }
        if spans.len() >= MAX_SPANS { return Vec::new(); }
        let Some(remaining) = text.get(cursor..) else { return Vec::new() };
        if fragment.trim().is_empty() {
            // Providers sometimes include a detached whitespace token, or
            // omit spaces from the combined text. Neither is timed text.
            if remaining.starts_with(&fragment) { cursor += fragment.len(); }
            continue;
        }
        let matched = remaining.find(&fragment)
            .filter(|offset| remaining[..*offset].trim().is_empty())
            .map(|offset| (offset, fragment.len()))
            .or_else(|| {
                // Only tolerate whitespace at word boundaries, never
                // rewrite the line or guess a changed word.
                let trimmed = fragment.trim();
                let rest = remaining.trim_start();
                rest.starts_with(trimmed).then_some((remaining.len() - rest.len(), trimmed.len()))
            });
        let Some((offset, length)) = matched else { return Vec::new() };
        let from = cursor + offset;
        let to = from + length;
        cursor = to;
        if let Some(start) = start.filter(|_| !fragment.trim().is_empty()) {
            spans.push(TimedLyricSpan {
                text_range: from..to, start, end, granularity,
            });
        }
    }
    spans
}

/// Parse an LRC timestamp exactly to nanosecond precision; no exponent,
/// non-finite float, negative timestamp or arithmetic overflow is accepted.
pub(super) fn lrc_timestamp(input: &str) -> Option<Duration> {
    let (m, s) = input.split_once(':')?;
    if m.is_empty() || !m.bytes().all(|c| c.is_ascii_digit()) { return None; }
    let minutes: u64 = m.parse().ok()?;
    let (whole, frac) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    if whole.is_empty() || !whole.bytes().all(|c| c.is_ascii_digit()) { return None; }
    let seconds: u64 = whole.parse().ok()?;
    if seconds >= 60 { return None; }
    let nanos = match frac {
        None => 0,
        Some(f) if !f.is_empty() && f.len() <= 9 && f.bytes().all(|c| c.is_ascii_digit()) =>
            f.parse::<u32>().ok()?.checked_mul(10u32.pow(9 - f.len() as u32))?,
        _ => return None,
    };
    Some(Duration::new(minutes.checked_mul(60)?.checked_add(seconds)?, nanos))
}

fn document_offset(input: &str) -> i64 {
    let mut offset = 0;
    for raw in input.lines() {
        let mut line = raw.trim().trim_start_matches('\u{feff}').trim_start();
        // Read bracketed metadata at the beginning of a physical line;
        // never treat sung text containing [offset:...] as an offset.
        while let Some(rest) = line.strip_prefix('[') {
            let Some((tag, tail)) = rest.split_once(']') else { break };
            if lrc_timestamp(tag).is_some() { break; }
            if let Some((key, value)) = tag.split_once(':') {
                if key.trim().eq_ignore_ascii_case("offset") {
                    if let Ok(value) = value.trim().parse::<i64>() {
                        if value.unsigned_abs() <= 86_400_000 { offset = value; }
                    }
                }
            }
            line = tail;
        }
    }
    offset
}

fn shift(position: Duration, from: Duration, to: Duration, offset_ms: i64) -> Option<Duration> {
    // Repeated line timestamps copy the source timing using relative spacing.
    // Positive LRC offsets advance display; negative offsets delay it.
    let relative = if to >= from {
        position.checked_add(to - from)?
    } else {
        position.saturating_sub(from - to)
    };
    let amount = Duration::from_millis(offset_ms.unsigned_abs());
    if offset_ms >= 0 { Some(relative.saturating_sub(amount)) }
    else { relative.checked_add(amount) }
}

// Consume only valid angle-bracket timestamp tags. Keep malformed tags
// literal; the bounded lookahead prevents quadratic scans on hostile text.
fn parse_body(body: &str) -> Result<(String, Vec<TimedLyricSpan>, Option<Duration>), &'static str> {
    let mut text = String::with_capacity(body.len());
    let mut marks: Vec<(usize, Duration)> = Vec::new();
    let mut cursor = 0;
    while cursor < body.len() {
        let Some(next) = body[cursor..].find('<') else {
            text.push_str(&body[cursor..]);
            break;
        };
        let at = cursor + next;
        text.push_str(&body[cursor..at]);
        let tail = &body.as_bytes()[at + 1..];
        let closing = tail.iter().take(40).position(|b| *b == b'>');
        if let Some(closing) = closing {
            let stop = at + 1 + closing;
            if let Some(time) = body.get(at + 1..stop).and_then(lrc_timestamp) {
                if marks.len() >= MAX_SPANS {
                    return Err("too many enhanced LRC timing tags");
                }
                marks.push((text.len(), time));
                cursor = stop + 1;
                continue;
            }
        }
        text.push('<');
        cursor = at + 1;
    }
    let mut spans = Vec::new();
    for (i, &(from, start)) in marks.iter().enumerate() {
        let next = marks.get(i + 1);
        let to = next.map_or(text.len(), |m| m.0);
        if from < to && !text[from..to].trim().is_empty() {
            spans.push(TimedLyricSpan {
                text_range: from..to,
                start,
                end: next.map(|m| m.1).filter(|end| *end > start),
                granularity: TimingGranularity::Segment,
            });
        }
    }
    // A trailing marker is an actual supplied endpoint. If absent, the
    // final fragment and line end remain unknown, not inferred.
    let end = marks.last().filter(|m| text[m.0..].trim().is_empty()).map(|m| m.1);
    Ok((text, spans, end))
}

pub(super) fn parse_lrc(input: &str, limit: Duration) -> Result<TimedLyrics, &'static str> {
    if input.len() > MAX_TIMING_BYTES { return Err("oversized LRC input"); }
    let offset = document_offset(input);
    let mut lines = Vec::new();
    let mut bytes = 0usize;
    let mut span_count = 0usize;
    for raw in input.lines() {
        let mut body = raw.trim().trim_start_matches('\u{feff}').trim_start();
        let mut timestamps = Vec::new();
        while let Some(rest) = body.strip_prefix('[') {
            let Some((tag, tail)) = rest.split_once(']') else { break };
            let Some(time) = lrc_timestamp(tag) else { break };
            timestamps.push(time);
            if timestamps.len() > MAX_LINES { return Err("too many LRC timestamps"); }
            body = tail;
        }
        let Some(&base) = timestamps.first() else { continue };
        let (text, spans, end) = parse_body(body.trim())?;
        let per_line = std::mem::size_of::<TimedLyricLine>()
            .saturating_add(text.len())
            .saturating_add(spans.len().saturating_mul(std::mem::size_of::<TimedLyricSpan>()));
        for timestamp in timestamps {
            let Some(start) = shift(timestamp, base, base, offset) else { continue };
            if start > limit { continue; }
            bytes = bytes.saturating_add(per_line);
            span_count = span_count.saturating_add(spans.len());
            if bytes > MAX_TIMING_BYTES || lines.len() >= MAX_LINES || span_count > MAX_SPANS {
                return Err("expanded LRC exceeds timing limits");
            }
            let mut repeated = Vec::with_capacity(spans.len());
            for span in &spans {
                let Some(start) = shift(span.start, base, timestamp, offset) else { continue };
                repeated.push(TimedLyricSpan {
                    start,
                    end: span.end.and_then(|end| shift(end, base, timestamp, offset)),
                    text_range: span.text_range.clone(),
                    granularity: span.granularity,
                });
            }
            lines.push(TimedLyricLine {
                text: text.clone(), start,
                end: end.and_then(|end| shift(end, base, timestamp, offset)),
                spans: repeated, ..Default::default()
            });
        }
    }
    TimedLyrics { lines, source_offset_ms: offset, ..Default::default() }
        .validated(limit).ok_or("no usable synchronized LRC lyrics")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ms(n: u64) -> Duration { Duration::from_millis(n) }
    fn parse(s: &str) -> TimedLyrics { parse_lrc(s, Duration::from_secs(120)).unwrap() }

    #[test]
    fn plain_lrc_preserves_multiple_timestamps_breaks_and_sorted_order() {
        let lyrics = parse("\u{feff}[ar:Synthetic]\n[00:10.25][00:02.5]Fixture\n[00:05]\n[00:03.125]Second");
        assert_eq!(lyrics.granularity, TimingGranularity::Line);
        assert_eq!(lyrics.lines.iter().map(|l| l.start).collect::<Vec<_>>(), [ms(2500),ms(3125),ms(5000),ms(10250)]);
        assert!(lyrics.lines[2].is_break());
        assert_eq!(lyrics.lines[0].text, "Fixture");
        assert_eq!(lyrics.lines[3].text, "Fixture");
        assert!(lyrics.lines.iter().all(|l| l.end.is_none()));
    }

    #[test]
    fn offset_applied_to_all_times_and_repeated_spans() {
        let lyrics = parse("[00:10][00:20]<00:10>A <00:10.250>世<00:10.750>界<00:11>\n[offset:+500]");
        assert_eq!(lyrics.source_offset_ms, 500);
        assert_eq!(lyrics.lines[0].start, ms(9500));
        assert_eq!(lyrics.lines[1].start, ms(19500));
        assert_eq!(lyrics.lines[1].spans[1].start, ms(19750));
        assert_eq!(lyrics.lines[1].spans[1].end, Some(ms(20250)));
        assert_eq!(lyrics.lines[1].span_text(&lyrics.lines[1].spans[1]), Some("世"));
        assert_eq!(lyrics.lines[1].end, Some(ms(20500)));
        assert_eq!(lyrics.granularity, TimingGranularity::Segment);
        assert_eq!(parse("[offset:-250]\n[00:01]Test").lines[0].start, ms(1250));
        assert_eq!(parse("[offset:+2000]\n[00:01]Test").lines[0].start, Duration::ZERO);
    }

    #[test]
    fn enhanced_lrc_never_invents_last_word_end() {
        let result = parse("[00:01]<00:01>one <00:02>two");
        let line = &result.lines[0];
        assert_eq!(line.text, "one two");
        assert_eq!(line.spans[0].end, Some(ms(2000)));
        assert_eq!(line.spans[1].end, None);
        assert_eq!(line.end, None);
    }

    #[test]
    fn timestamp_validation_and_literal_angle_brackets() {
        assert_eq!(lrc_timestamp("1:02.123456789"), Some(Duration::new(62,123456789)));
        for invalid in ["-1:02", "00:-1", "00:60", "00:NaN", "00:1e2", "1:1.1234567890", "18446744073709551615:1"] {
            assert!(lrc_timestamp(invalid).is_none(), "{invalid}");
        }
        assert_eq!(parse("[00:01]Fixture <not a time> <00:NaN>").lines[0].text, "Fixture <not a time> <00:NaN>");
        assert!(parse_lrc("[00:01]\n[00:02]", Duration::from_secs(10)).is_err());
    }

    #[test]
    fn expansion_is_bounded() {
        let input = format!("{}{}", "[00:01]".repeat(2_000), "x".repeat(10_000));
        assert!(parse_lrc(&input, Duration::from_secs(10)).is_err());
    }

    #[test]
    fn alignment_uses_exact_utf8_ranges_without_guessing() {
        let spans = aligned_spans("é नमस्ते 日", [
            ("é".into(), Some(ms(100)), Some(ms(200))),
            ("नमस्ते".into(), Some(ms(200)), Some(ms(300))),
            ("日".into(), Some(ms(300)), None),
        ], TimingGranularity::Word);
        assert_eq!(spans.len(), 3);
        assert_eq!(&"é नमस्ते 日"[spans[1].text_range.clone()], "नमस्ते");
        assert!(aligned_spans("A B", [("X".into(), Some(ms(100)), None)], TimingGranularity::Word).is_empty());
    }

    #[test]
    fn bad_segments_dropped_and_explicit_blank_marker_sorted_first() {
        let data = TimedLyrics { lines: vec![
            TimedLyricLine { text: "é".into(), start: ms(100), end: Some(ms(200)), spans: vec![
                TimedLyricSpan { text_range: 1..2, start: ms(100), end: Some(ms(200)), granularity: TimingGranularity::Word },
            ], ..Default::default() },
            TimedLyricLine { start: ms(100), ..Default::default() },
        ], ..Default::default() }.validated(ms(1000)).unwrap();
        assert!(data.lines[0].is_break());
        assert!(data.lines[1].spans.is_empty());
        assert_eq!(data.granularity, TimingGranularity::Line);
    }
}
