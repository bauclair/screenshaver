// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure display projection of an immutable, independently sourced lyric timeline.
//! No network, MPRIS, GL, or database operations during projection.
use super::{LyricsState,settings::{self,SynchronizationMode},timing::{TimedLyrics,TimedLyricLine,TimingGranularity,LyricsAttribution}};
use std::{ops::Range,time::{Duration,Instant}};

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) enum HighlightPhase { Sung, Active }
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct HighlightRange { pub range:Range<usize>, pub phase:HighlightPhase }
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct PresentedVoice { pub text:String,pub highlights:Option<Vec<HighlightRange>> }
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct UnisonCredits { pub song_url:String,pub contributor:String,pub contributor_url:String }
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct PanelDetails {
    pub source:String,
    pub quality:TimingGranularity,
    // None is line display; Some(empty) is timed text before the first onset.
    pub highlights:Option<Vec<HighlightRange>>,
    pub secondary:Vec<PresentedVoice>,
    pub credits:Option<UnisonCredits>,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) struct CreditRect { pub x:u32,pub y:u32,pub width:u32,pub height:u32 }
impl CreditRect {
    fn contains(self,x:f64,y:f64)->bool{
        x.is_finite()&&y.is_finite()&&x>=f64::from(self.x)&&y>=f64::from(self.y)
            &&x<f64::from(self.x.saturating_add(self.width))&&y<f64::from(self.y.saturating_add(self.height))
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct CreditHitboxes {
    pub credits:UnisonCredits,pub song:CreditRect,pub contributor:CreditRect,
}
impl CreditHitboxes {
    pub fn url_at(&self,x:f64,panel_y:f64)->Option<&str>{
        if self.song.contains(x,panel_y){Some(&self.credits.song_url)}
        else if self.contributor.contains(x,panel_y){Some(&self.credits.contributor_url)}else{None}
    }
}
/// Geometry comes from the last successfully uploaded panel, with actual
/// rendered links. Coordinates are local to the target's drawable viewport.
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct PanelBounds {
    pub width:u32,pub surface_height:u32,pub panel_height:u32,pub navigation_width:u32,
    pub credits:Option<CreditHitboxes>,
}
impl PanelBounds {
    pub fn contains(&self,x:f64,y:f64)->bool{
        self.width>0&&self.panel_height>0&&self.surface_height>0&&x.is_finite()&&y.is_finite()
            &&x>=0.&&x<f64::from(self.width)&&y>=f64::from(self.surface_height.saturating_sub(self.panel_height))&&y<f64::from(self.surface_height)
    }
    pub fn credit_url_at(&self,x:f64,y:f64)->Option<&str>{
        if !self.contains(x,y){return None}
        self.credits.as_ref()?.url_at(x,y-f64::from(self.surface_height.saturating_sub(self.panel_height)))
    }
    pub fn navigation_at(&self,x:f64,y:f64)->Option<bool>{
        if !self.contains(x,y)||self.credit_url_at(x,y).is_some()||self.navigation_width==0{return None}
        let inset=self.navigation_width.min(self.width/2);
        if x<f64::from(inset){Some(true)}else if x>=f64::from(self.width-inset){Some(false)}else{None}
    }
    pub fn fraction_at(&self,x:f64,y:f64)->Option<f64>{
        if !self.contains(x,y)||self.credit_url_at(x,y).is_some(){return None}
        let inset=f64::from(self.navigation_width.min(self.width/2));
        let track=f64::from(self.width)-2.*inset;
        if track<=0.||x<inset||x>=f64::from(self.width)-inset{return None}
        Some(((x-inset)/track).clamp(0.,1.))
    }
}

fn allowed_id(s:&str,max:usize)->bool{
    !s.is_empty()&&s.len()<=max&&s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'))
}
fn verified_credit_url(value:&str,path:&str)->bool{
    let Some(id)=value.strip_prefix("https://unison.betterlyrics.org/").and_then(|v|v.strip_prefix(path))else{return false};
    allowed_id(id,128)&&(path!="song/"||id.len()==11)
}
pub(super) fn identifies_unison(source:&str,a:&LyricsAttribution)->bool{
    source.eq_ignore_ascii_case("unison")||source.eq_ignore_ascii_case("dux/unison")
        ||a.name.eq_ignore_ascii_case("unison")||a.text.to_ascii_lowercase().contains("lyrics from unison")
        ||a.url.starts_with("https://unison.betterlyrics.org/")
        ||a.contributor_url.starts_with("https://unison.betterlyrics.org/")
}
pub(super) fn validated_credits(a:&LyricsAttribution)->Option<UnisonCredits>{
    if !verified_credit_url(&a.url,"song/")||!verified_credit_url(&a.contributor_url,"curator/")
        ||a.contributor.trim().is_empty()||a.contributor.len()>256
        ||a.contributor.chars().any(|c|c.is_control()||matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')){return None}
    Some(UnisonCredits{song_url:a.url.clone(),contributor:a.contributor.clone(),contributor_url:a.contributor_url.clone()})
}
fn credits(t:&TimedLyrics)->Option<Option<UnisonCredits>>{
    if identifies_unison(&t.source,&t.attribution)
        ||t.upstream_source.as_deref().is_some_and(|s|s.eq_ignore_ascii_case("unison")){
        Some(Some(validated_credits(&t.attribution)?))
    }else{Some(None)}
}
/// Called only on an explicit user click in an unlocked interactive window.
/// Strict allowlist: no arbitrary provider-supplied URLs or shell commands.
pub(crate) fn open_credit_url(url:&str){
    if !verified_credit_url(url,"song/")&&!verified_credit_url(url,"curator/"){return}
    let url=url.to_owned();
    let _=std::thread::Builder::new().name("lyrics-credit-link".into()).spawn(move||{
        // Reap the short-lived opener off the render/event thread.
        if !std::process::Command::new("xdg-open").arg(&url).status().is_ok_and(|s|s.success()){
            if !std::process::Command::new("gio").args(["open",&url]).status().is_ok_and(|s|s.success()){
                super::log_warning("[LYRICS] Unable to open Unison credit link; install xdg-utils or a desktop URL opener");
            }
        }
    });
}
fn score(mode:SynchronizationMode,q:TimingGranularity)->u8{
    use SynchronizationMode as M; use TimingGranularity as G;
    match (mode,q){
        (_,G::None)=>0,(_,G::Line)=>1,
        (M::Line,_)=>1,
        (M::Word,G::Word)|(M::Syllable,G::Syllable)|(M::BestAvailable,G::Syllable)=>4,
        (M::Word,G::Syllable)|(M::Syllable,G::Word)|(M::BestAvailable,G::Word)=>3,
        (_,G::Segment)=>2
    }
}
fn select(state:&LyricsState)->Option<&TimedLyrics>{
    let snapshot=state.timed_lyrics.as_ref()?;
    let primary=snapshot.primary.as_ref();
    // Instrumental primary is authoritative; never import unrelated lyrics.
    if primary.instrumental {return Some(primary)}
    let primary=credits(primary).is_some().then_some(primary);
    let alt=snapshot.alternate.as_deref().filter(|t|!t.instrumental&&credits(t).is_some());
    match (primary,alt) {
        (Some(p),Some(a)) if score(state.synchronization_mode,a.granularity)>score(state.synchronization_mode,p.granularity)=>Some(a),
        (Some(p),_)=>Some(p),(None,a)=>a
    }
}
// Prefix-based pixel highlighting intentionally falls back for bidi and
// shaping-dependent scripts. Keep the complete line in the original font.
pub(crate) fn logical_highlight_safe(text:&str)->bool{
    !text.chars().any(|c|matches!(c,'\u{0590}'..='\u{08ff}'|'\u{0900}'..='\u{109f}'|
        '\u{1780}'..='\u{17ff}'|'\u{1900}'..='\u{1cff}'|'\u{200c}'..='\u{200f}'|
        '\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{fb1d}'..='\u{fdff}'|'\u{fe70}'..='\u{feff}'))
}

fn highlight(line:&TimedLyricLine,pos:Duration,mode:SynchronizationMode)->Option<Vec<HighlightRange>>{
    if mode==SynchronizationMode::Line||line.spans.is_empty()||!logical_highlight_safe(&line.text){return None}
    let mut out=Vec::new();
    for (i,span) in line.spans.iter().enumerate(){
        if span.start>pos {break}
        // A start-only span is a visual onset, not a manufactured endpoint.
        // Hold it until another explicit onset or an explicit line end.
        let ended=span.end.is_some_and(|e|pos>=e)
            ||line.spans.get(i+1).is_some_and(|next|pos>=next.start)
            ||line.end.is_some_and(|e|pos>=e);
        if line.text.get(span.text_range.clone()).is_some(){
            out.push(HighlightRange{range:span.text_range.clone(),phase:if ended{HighlightPhase::Sung}else{HighlightPhase::Active}})
        }
    }
    Some(out)
}
pub(super) fn project_at(state:&mut LyricsState,now:Instant){
    state.panel_details=None;
    if state.timed_lyrics.is_none(){return}
    // Work from Arcs rather than copying a provider's complete timeline.
    if state.progress.is_none(){
        let primary=state.timed_lyrics.as_ref().unwrap().primary.as_ref();
        if let Some(credit)=credits(primary){
            state.panel_details=Some(PanelDetails{source:primary.source.clone(),quality:TimingGranularity::Line,
                highlights:None,secondary:vec![],credits:credit});
            if primary.instrumental{state.previous=None;state.current=None;state.next=None;}
        }else{state.previous=None;state.current=None;state.next=None;}
        return
    }
    let Some(t)=select(state) else {
        // Defense in depth: no legacy text can escape without required credits.
        state.previous=None;state.current=None;state.next=None;return
    };
    let Some(credit)=credits(t) else {
        state.previous=None;state.current=None;state.next=None;return
    };
    let detail=|quality,highlights,secondary|PanelDetails{source:t.source.clone(),quality,highlights,secondary,credits:credit.clone()};
    let pos=state.progress.as_ref().and_then(|p|{
        let media=p.position.saturating_add(if p.playing {now.saturating_duration_since(p.observed_at).min(super::vocal::MAX_CLOCK_AGE)}else{Duration::ZERO});
        let media=if p.duration.is_zero(){media}else{media.min(p.duration)};
        settings::lyric_position(media,state.lyrics_offset_ms)
    });
    let Some(pos)=pos else{
        let details=detail(t.granularity,None,vec![]);
        state.previous=None;state.current=None;state.next=None;state.panel_details=Some(details);return
    };
    if t.instrumental{
        let details=detail(TimingGranularity::None,None,vec![]);
        state.previous=None;state.current=None;state.next=None;state.panel_details=Some(details);return
    }
    let upper=t.lines.partition_point(|l|l.start<=pos);
    let active=(0..upper).rev().find(|&i|!t.lines[i].background);
    let Some(i)=active else{
        let details=detail(t.granularity,None,vec![]);
        state.previous=None;state.current=None;state.next=None;state.panel_details=Some(details);return
    };
    let line=&t.lines[i];
    let previous=t.lines[..i].iter().rev().find(|l|!l.background&&l.start<line.start).map(|l|l.text.clone());
    // Same-time or grouped alternate lead voices are rendered separately,
    // not mistaken for the next lyric in the contextual marquee.
    let next=t.lines[i+1..].iter().find(|l|!l.background&&l.start>line.start).map(|l|l.text.clone());
    let highlights=highlight(line,pos,state.synchronization_mode);
    let quality=if highlights.is_some(){line.spans.iter().map(|s|s.granularity).max_by_key(|q|score(SynchronizationMode::BestAvailable,*q)).unwrap_or(TimingGranularity::Line)}else{TimingGranularity::Line};
    let mut secondary=Vec::new();
    if state.synchronization_mode!=SynchronizationMode::Line&&!line.is_break(){
        // Bound work even for malformed files with thousands of overlapping lines.
        for (j,other) in t.lines[..upper].iter().enumerate().rev().take(128){
            if i==j||other.is_break()||other.text==line.text{continue}
            let same_group=line.group.is_some()&&line.group==other.group;
            let different_voice=line.voice.is_some()&&other.voice.is_some()&&line.voice!=other.voice;
            let overlaps=other.end.is_some_and(|e|pos<e);
            let active=if other.background{
                (same_group||overlaps)&&other.end.is_none_or(|e|pos<e)
            }else{different_voice&&(other.start==line.start||overlaps)&&other.end.is_none_or(|e|pos<e)};
            if !active{continue}
            secondary.push(PresentedVoice{text:other.text.clone(),highlights:highlight(other,pos,state.synchronization_mode)});
            if secondary.len()>=2 {break}
        }
        secondary.reverse();
    }
    let current=Some(line.text.clone());
    let details=detail(quality,highlights,secondary);
    state.previous=previous;state.current=current;state.next=next;state.panel_details=Some(details);
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::{TrackProgress,timing::{TimedLyricSpan,TimedLyricsSnapshot}};
    use std::sync::Arc;
    fn ms(n:u64)->Duration{Duration::from_millis(n)}
    fn line(text:&str,start:u64,end:u64,q:TimingGranularity)->TimedLyricLine{
        let split=text.char_indices().nth(1).map_or(text.len(),|(i,_)|i);
        TimedLyricLine{text:text.into(),start:ms(start),end:Some(ms(end)),spans:if q==TimingGranularity::Line{vec![]}else{vec![
            TimedLyricSpan{text_range:0..split,start:ms(start),end:Some(ms(start+200)),granularity:q},
            TimedLyricSpan{text_range:split..text.len(),start:ms(start+300),end:None,granularity:q}
        ]},..Default::default()}
    }
    fn state(primary:TimedLyrics,alternate:Option<TimedLyrics>,pos:u64,mode:SynchronizationMode)->LyricsState{
        LyricsState{timed_lyrics:Some(Arc::new(TimedLyricsSnapshot{primary:Arc::new(primary),alternate:alternate.map(Arc::new)})),
            progress:Some(TrackProgress{position:ms(pos),duration:ms(10000),observed_at:Instant::now(),playing:false}),
            synchronization_mode:mode,..Default::default()}
    }
    fn timeline(source:&str,q:TimingGranularity,text:&str)->TimedLyrics{
        TimedLyrics{source:source.into(),granularity:q,lines:vec![line(text,1000,2000,q),line("Next",2200,3000,q)],..Default::default()}
    }
    fn attribution()->LyricsAttribution{LyricsAttribution{name:"Unison".into(),url:"https://unison.betterlyrics.org/song/AbcDEF123_-".into(),contributor:"Synthetic contributor".into(),contributor_url:"https://unison.betterlyrics.org/curator/fixture-key".into(),..Default::default()}}
    #[test] fn independent_alternate_and_offsets_and_unicode(){
        let p=timeline("Primary",TimingGranularity::Line,"Alpha");
        let a=timeline("Alternate",TimingGranularity::Syllable,"é中");
        let mut s=state(p,Some(a),1000,SynchronizationMode::Syllable);
        s.lyrics_offset_ms=350;project_at(&mut s,Instant::now());
        assert_eq!(s.current.as_deref(),Some("é中"));
        let d=s.panel_details.unwrap();assert_eq!(d.source,"Alternate");
        let h=d.highlights.unwrap();assert_eq!(h[0].range,0..2);assert_eq!(h[0].phase,HighlightPhase::Sung);
        assert_eq!(h[1].range,2..5);assert_eq!(h[1].phase,HighlightPhase::Active);
    }
    #[test] fn line_mode_default_and_backwards_seek(){
        let p=timeline("Primary",TimingGranularity::Word,"ab");
        let a=timeline("Alternate",TimingGranularity::Syllable,"cd");
        let mut s=state(p,Some(a),1450,SynchronizationMode::Line);
        project_at(&mut s,Instant::now());assert_eq!(s.current.as_deref(),Some("ab"));assert!(s.panel_details.as_ref().unwrap().highlights.is_none());
        s.synchronization_mode=SynchronizationMode::Word;
        project_at(&mut s,Instant::now());assert_eq!(s.panel_details.as_ref().unwrap().highlights.as_ref().unwrap().len(),2);
        s.progress.as_mut().unwrap().position=ms(1050);project_at(&mut s,Instant::now());
        assert_eq!(s.panel_details.as_ref().unwrap().highlights.as_ref().unwrap().len(),1);
        s.progress.as_mut().unwrap().position=ms(500);project_at(&mut s,Instant::now());assert!(s.current.is_none());
    }
    #[test] fn stable_frame_key_pause_and_unknown_duration(){
        let p=timeline("Fixture",TimingGranularity::Word,"ab");
        let mut s=state(p,None,1000,SynchronizationMode::Word);
        let now=Instant::now();
        project_at(&mut s,now);let old=s.clone();
        project_at(&mut s,now+Duration::from_secs(10));assert!(s.same_text(&old));
        s.progress.as_mut().unwrap().playing=true;
        s.progress.as_mut().unwrap().observed_at=now;
        project_at(&mut s,now+ms(100));assert!(s.same_text(&old));
        project_at(&mut s,now+ms(5000));
        assert_eq!(s.current.as_deref(),Some("ab")); // stale clock extrapolation is bounded
        s.progress=None;project_at(&mut s,now);assert_eq!(s.current.as_deref(),Some("ab"));
        assert!(s.panel_details.unwrap().highlights.is_none());
        assert!(!logical_highlight_safe("مرحبا"));
    }
    #[test] fn grouped_background_and_gap(){
        let mut p=timeline("Fixture",TimingGranularity::Segment,"ab");
        p.lines[0].group=Some(1);let mut bg=line("xy",1050,1500,TimingGranularity::Segment);bg.group=Some(1);bg.background=true;
        p.lines.insert(1,bg);
        let mut s=state(p,None,1250,SynchronizationMode::BestAvailable);project_at(&mut s,Instant::now());
        let d=s.panel_details.as_ref().unwrap();assert_eq!(d.secondary.len(),1);
        assert_eq!(d.highlights.as_ref().unwrap()[0].phase,HighlightPhase::Sung);
        s.progress.as_mut().unwrap().position=ms(1600);project_at(&mut s,Instant::now());assert!(s.panel_details.as_ref().unwrap().secondary.is_empty());
    }
    #[test] fn attribution_fails_closed_and_geometry_is_exact(){
        let mut p=timeline("Unison",TimingGranularity::Line,"ab");
        let mut s=state(p.clone(),None,1100,SynchronizationMode::Line);project_at(&mut s,Instant::now());assert!(s.current.is_none());
        p.attribution=attribution();let mut s=state(p,None,1100,SynchronizationMode::Line);project_at(&mut s,Instant::now());
        let c=s.panel_details.unwrap().credits.unwrap();
        let hit=CreditHitboxes{credits:c.clone(),song:CreditRect{x:0,y:0,width:320,height:18},contributor:CreditRect{x:0,y:18,width:320,height:20}};
        assert_eq!(hit.url_at(100.,4.),Some(c.song_url.as_str()));assert_eq!(hit.url_at(100.,18.),Some(c.contributor_url.as_str()));
        let bounds=PanelBounds{width:320,surface_height:200,panel_height:60,navigation_width:20,credits:Some(hit.clone())};
        assert_eq!(bounds.credit_url_at(10.,141.),Some(c.song_url.as_str()));
        assert!(bounds.navigation_at(10.,141.).is_none());
        assert!(bounds.fraction_at(160.,160.).is_none());
        assert_eq!(bounds.navigation_at(10.,180.),Some(true));
        assert_eq!(bounds.fraction_at(160.,180.),Some(0.5));
        assert!(hit.url_at(100.,38.).is_none());assert!(hit.url_at(f64::NAN,2.).is_none());
        let mut a=attribution();a.url="https://unison.betterlyrics.org.evil.invalid/song/AbcDEF123_-".into();assert!(validated_credits(&a).is_none());
    }
}
