// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only projection of verified lyric intervals for Audio Motion.
//! No provider access, lyric display dependency, or audio amplitude estimation.
use super::{TrackProgress, VocalTimingState, settings, timing::{TimedLyrics, TimedLyricLine}};
use std::{collections::HashMap, time::{Duration, Instant}};

/// Match the presentation clock's bounded between-poll extrapolation.
/// Audio Motion falls back to FFT-only when a clock observation becomes stale
/// rather than holding the last vocal gate indefinitely.
pub(super) const MAX_CLOCK_AGE: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Interval { start: Duration, end: Duration }

fn push(out: &mut Vec<Interval>, start: Duration, end: Duration) {
    if start < end { out.push(Interval { start, end }); }
}

/// Merge each evidence class independently. Active evidence always wins over
/// uncertainty from a different, overlapping voice. Runtime lookup is O(log n).
fn union(mut ranges: Vec<Interval>) -> Vec<Interval> {
    ranges.sort_unstable_by_key(|r| (r.start, r.end));
    let mut merged: Vec<Interval> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut().filter(|last| range.start <= last.end) {
            last.end = last.end.max(range.end);
        } else { merged.push(range); }
    }
    // Keep cache accounting close to actual memory usage.
    merged.shrink_to_fit();
    merged
}
fn contains(ranges: &[Interval], cursor: Duration) -> bool {
    ranges.partition_point(|r| r.start <= cursor).checked_sub(1)
        .is_some_and(|i| cursor < ranges[i].end)
}

/// Only call a gap between timed fragments reliable when the fragments cover
/// all of the phrase's non-whitespace text. Never manufacture syllable
/// durations or use a next onset as an explicit measured end.
fn complete_text_coverage(line: &TimedLyricLine) -> bool {
    if line.spans.is_empty() { return false; }
    let mut cursor = 0;
    for span in &line.spans {
        if span.text_range.start < cursor
            || !line.text.get(cursor..span.text_range.start).is_some_and(|gap| gap.trim().is_empty())
            || !line.span_text(span).is_some_and(|text| !text.trim().is_empty())
        { return false; }
        cursor = span.text_range.end;
    }
    line.text.get(cursor..).is_some_and(|tail| tail.trim().is_empty())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VocalTimeline {
    // No lyric strings or per-render allocations. This index is derived from
    // one validated source only, never a union of separate provider results.
    source: String,
    active: Vec<Interval>,
    unknown: Vec<Interval>,
}

impl VocalTimeline {
    pub(super) fn from_timing(timed: &TimedLyrics) -> Option<Self> {
        // An instrumental result or a purely onset-only source does not
        // provide the bounded vocal timing required by the existing effect.
        if timed.instrumental { return None; }
        let mut active = Vec::new();
        let mut unknown = Vec::new();
        // The normalizer sorts lines by onset. Process equal-time groups
        // together so a same-time stanza marker or independent lead/background
        // part cannot falsely terminate the previous unknown phrase.
        let mut next_by_voice = HashMap::<(bool, Option<&str>), Duration>::new();
        let mut upper = timed.lines.len();
        while upper > 0 {
            let start = timed.lines[upper - 1].start;
            let lower = timed.lines[..upper].partition_point(|line| line.start < start);
            for line in &timed.lines[lower..upper] {
                if line.is_break() { continue; }
                let lane = (line.background, line.voice.as_deref());
                let uncertain_end = line.end.filter(|end| *end > line.start)
                    .or_else(|| next_by_voice.get(&lane).copied().filter(|next|
                        line.spans.last().is_none_or(|span| span.start < *next)))
                    .unwrap_or(Duration::MAX);
                let complete = complete_text_coverage(line);
                let has_bounded_span = line.spans.iter().any(|span| span.end.is_some_and(|end| end > span.start));
                if !complete || !has_bounded_span {
                    if let Some(end) = line.end.filter(|end| *end > line.start) {
                        // Trust a supplied line interval if the granular text
                        // is incomplete. A partially mapped phrase cannot
                        // prove silence in gaps between its mapped fragments.
                        push(&mut active, line.start, end);
                        continue;
                    }
                    // Unknown phrase coverage: the next same-voice onset is
                    // a boundary for uncertainty, NOT an inferred vocal end.
                    push(&mut unknown, line.start, uncertain_end);
                }
                for span in &line.spans {
                    if let Some(end) = span.end.filter(|end| *end > span.start) {
                        push(&mut active, span.start, end);
                    } else if complete {
                        // A missing endpoint is never a silent gap. Keep the
                        // remainder uncertain until a real line/phrase boundary.
                        push(&mut unknown, span.start, uncertain_end);
                    }
                }
            }
            for line in &timed.lines[lower..upper] {
                next_by_voice.insert((line.background, line.voice.as_deref()), start);
            }
            upper = lower;
        }
        if active.is_empty() { return None; }
        Some(Self { source: timed.source.clone(), active: union(active), unknown: union(unknown) })
    }

    pub(super) fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.source.capacity()
            + (self.active.capacity() + self.unknown.capacity()) * std::mem::size_of::<Interval>()
    }

    pub(super) fn diagnostic(&self) -> (&str, usize, usize) {
        (&self.source, self.active.len(), self.unknown.len())
    }

    fn at(&self, cursor: Option<Duration>) -> VocalTimingState {
        let active = cursor.is_some_and(|pos| contains(&self.active, pos));
        let unknown = !active && cursor.is_some_and(|pos| contains(&self.unknown, pos));
        VocalTimingState { available: !unknown, active, current_line: None }
    }

    pub(super) fn at_clock(&self, progress: &TrackProgress, offset_ms: i32, now: Instant) -> VocalTimingState {
        let age = now.saturating_duration_since(progress.observed_at);
        if !progress.playing || age > MAX_CLOCK_AGE { return VocalTimingState::default(); }
        let position = progress.position.saturating_add(age);
        // Reaching the real track end cannot keep a malformed overrun active.
        if !progress.duration.is_zero() && position >= progress.duration {
            return self.at(None);
        }
        self.at(settings::lyric_position(position, offset_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::timing::{TimedLyricSpan, TimingGranularity};

    fn ms(n: u64) -> Duration { Duration::from_millis(n) }
    fn line(start: u64, end: Option<u64>, text: &str) -> TimedLyricLine {
        TimedLyricLine { start: ms(start), end: end.map(ms), text: text.into(), ..Default::default() }
    }
    fn span(a: usize, b: usize, start: u64, end: Option<u64>) -> TimedLyricSpan {
        TimedLyricSpan { text_range: a..b, start: ms(start), end: end.map(ms), granularity: TimingGranularity::Word }
    }
    fn index(lines: Vec<TimedLyricLine>) -> Option<VocalTimeline> {
        let t = TimedLyrics { lines, ..Default::default() }.validated(ms(60000))?;
        VocalTimeline::from_timing(&t)
    }
    fn assert_at(t: &VocalTimeline, at: u64, available: bool, active: bool) {
        let s = t.at(Some(ms(at)));
        assert_eq!((s.available, s.active), (available, active), "at {at} ms");
        assert!(s.current_line.is_none());
    }
    #[test]
    fn verified_word_gaps_override_full_line_interval_and_are_half_open() {
        let mut l = line(1000, Some(4000), "one two");
        l.spans = vec![span(0,3,1100,Some(1500)), span(4,7,2000,Some(2400))];
        let t = index(vec![l]).unwrap();
        assert_at(&t, 1000, true, false);
        assert_at(&t, 1100, true, true);
        assert_at(&t, 1499, true, true);
        assert_at(&t, 1500, true, false);
        assert_at(&t, 1999, true, false);
        assert_at(&t, 2000, true, true);
        assert_at(&t, 2400, true, false);
    }
    #[test]
    fn overlapping_and_background_voice_intervals_are_unioned() {
        let mut lead = line(1000, Some(8000), "lead");
        lead.spans = vec![span(0,4,1000,Some(5000))];
        let mut backing = line(2000, Some(7000), "back");
        backing.background = true;
        let mut short = line(3000, Some(3500), "short");
        short.voice = Some("other".into());
        let t = index(vec![lead, backing, short]).unwrap();
        assert_at(&t, 3500, true, true);
        assert_at(&t, 6500, true, true);
        assert_at(&t, 7000, true, false);
        assert_eq!(t.active.len(), 1);
    }
    #[test]
    fn absent_or_incomplete_timing_is_not_invented() {
        assert!(index(vec![line(1000,None,"text only"),line(3000,None,"another")]).is_none());
        let mut incomplete = line(1000, Some(3000), "not timed");
        incomplete.spans = vec![span(0,3,1200,Some(1500))];
        let t = index(vec![incomplete]).unwrap();
        assert_at(&t, 2700, true, true); // fall back to the real phrase interval
        assert_at(&t, 3000, true, false);
        let mut partial = line(4000, None, "a b");
        partial.spans = vec![span(0,1,4000,Some(4300)),span(2,3,4500,None)];
        let t = index(vec![line(1000,Some(2000),"known"),partial,line(8000,Some(9000),"next")]).unwrap();
        assert_at(&t, 4300, true, false);
        assert_at(&t, 4600, false, false);
        assert_at(&t, 8000, true, true);
        assert_at(&t, 9000, true, false);
    }
    #[test]
    fn unknown_line_does_not_claim_silence_and_active_overlap_wins() {
        let mut backing = line(2000, None, "onset only");
        backing.background = true;
        backing.voice = Some("b".into());
        let mut end = line(7000, Some(8000), "next backing");
        end.background = true;
        end.voice = backing.voice.clone();
        let t = index(vec![line(1000,Some(3000),"lead"),backing,
            line(5000,Some(6000),"another lead"),end]).unwrap();
        assert_at(&t, 2900, true, true);
        assert_at(&t, 3100, false, false);
        assert_at(&t, 5500, true, true);
        assert_at(&t, 6500, false, false);
        assert_at(&t, 7000, true, true);
        assert_at(&t, 8000, true, false);
    }
    #[test]
    fn timing_can_use_unicode_and_explicit_breaks_without_slicing_text() {
        let mut unicode = line(1000, Some(2000), "é 中");
        unicode.spans = vec![span(0,2,1100,Some(1300)),span(3,6,1500,Some(1800))];
        let t = index(vec![unicode,line(3000,None,"uncertain"),line(4000,None,""),line(5000,Some(6000),"next")]).unwrap();
        assert_at(&t, 1400, true, false);
        assert_at(&t, 1600, true, true);
        assert_at(&t, 3400, false, false);
        assert_at(&t, 4500, true, false);
    }
    #[test]
    fn real_clock_offset_seek_pause_and_stall_are_safe() {
        let t = index(vec![line(1000,Some(1200),"short"),line(2000,Some(2500),"another")]).unwrap();
        let now = Instant::now();
        let mut p = TrackProgress {position:ms(950),duration:ms(10000),observed_at:now,playing:true};
        assert!(t.at_clock(&p,0,now+ms(60)).active);
        assert!(!t.at_clock(&p,0,now+ms(250)).active);
        assert!(!t.at_clock(&p,0,now+ms(251)).available);
        assert!(t.at_clock(&p,100,now).active);
        assert!(!t.at_clock(&p,-100,now).active);
        p.position=ms(2100);
        assert!(t.at_clock(&p,0,now).active);
        p.position=ms(1100); // backward seek; no old interval latch
        assert!(t.at_clock(&p,0,now).active);
        p.playing=false;
        assert!(!t.at_clock(&p,0,now).available);
        p.playing=true;
        p.duration=ms(1100);
        assert!(!t.at_clock(&p,0,now).active);
    }
    #[test]
    fn explicit_instrumental_preserves_fft_fallback() {
        let t = TimedLyrics { instrumental: true, ..Default::default() };
        assert!(VocalTimeline::from_timing(&t).is_none());
    }
}
