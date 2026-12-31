// SPDX-License-Identifier: GPL-3.0-or-later
//! Bounded music TTML reader. No external entities, network resources or
//! generated word boundaries. Unsupported timing containers fail closed.
use super::timing::{TimedLyrics,TimedLyricLine,TimedLyricSpan,TimingGranularity,LyricsVoice};
use quick_xml::{Reader,events::{Event,BytesStart}};
use std::time::Duration;

const MAX_BYTES:usize=2*1024*1024;
const MAX_EVENTS:usize=65_536;
const MAX_DEPTH:usize=48;
#[derive(Default)]
struct Node { name:String, attrs:Vec<(String,String)>, children:Vec<Child> }
enum Child { Element(Node), Text(String) }
fn local(s:&str)->&str { s.rsplit(':').next().unwrap_or(s) }
impl Node {
    fn attr(&self,key:&str)->Option<&str> {
        self.attrs.iter().find(|(k,_)|local(k)==key).map(|(_,v)|v.as_str())
    }
    fn elements(&self)->impl Iterator<Item=&Node> {
        self.children.iter().filter_map(|c|match c {Child::Element(n)=>Some(n), _=>None})
    }
}
fn node(e:&BytesStart<'_>,reader:&Reader<&[u8]>)->Option<Node> {
    let name=local(std::str::from_utf8(e.name().as_ref()).ok()?).to_owned();
    let mut n=Node{name,..Default::default()};
    for a in e.attributes() {
        let a=a.ok()?;
        let key=std::str::from_utf8(a.key.as_ref()).ok()?.to_owned();
        let value=a.decode_and_unescape_value(reader.decoder()).ok()?.into_owned();
        if n.attrs.len()>=64 || key.len()>256 || value.len()>4096 {return None}
        n.attrs.push((key,value));
    }
    Some(n)
}
fn tree(xml:&str)->Option<Node> {
    if xml.len()>MAX_BYTES {return None}
    let mut reader=Reader::from_str(xml.trim_start_matches('\u{feff}'));
    let mut stack=vec![Node::default()];
    for _ in 0..MAX_EVENTS {
        match reader.read_event().ok()? {
            Event::Start(e) => {if stack.len()>=MAX_DEPTH {return None} stack.push(node(&e,&reader)?);}
            Event::Empty(e) => {stack.last_mut()?.children.push(Child::Element(node(&e,&reader)?));}
            Event::End(_) => {if stack.len()<=1 {return None} let n=stack.pop()?; stack.last_mut()?.children.push(Child::Element(n));}
            Event::Text(e) => stack.last_mut()?.children.push(Child::Text(e.decode().ok()?.into_owned())),
            Event::CData(e) => stack.last_mut()?.children.push(Child::Text(e.decode().ok()?.into_owned())),
            Event::GeneralRef(e) => {
                let value=if let Some(c)=e.resolve_char_ref().ok()? {
                    if c.is_control() && !matches!(c,'\n'|'\r'|'\t') {return None}
                    c.to_string()
                } else {match e.decode().ok()?.as_ref() {
                    "amp"=>"&","lt"=>"<","gt"=>">","quot"=>"\"","apos"=>"'",_=>return None
                }.into()};
                stack.last_mut()?.children.push(Child::Text(value));
            }
            Event::Comment(_) | Event::Decl(_) => {}
            Event::DocType(_) | Event::PI(_) => return None,
            Event::Eof => {
                if stack.len()!=1 {return None}
                let mut root=stack.pop()?.children.into_iter();
                let first=root.find_map(|c|match c {Child::Element(n)=>Some(n),Child::Text(t) if t.trim().is_empty()=>None,_=>Some(Node::default())})?;
                if first.name!="tt" || root.any(|c|match c {Child::Text(t)=>!t.trim().is_empty(),_=>true}) {return None}
                return Some(first)
            }
        }
    }
    None
}
#[derive(Clone,Copy)]
pub(super) enum Dialect { Music, Local }
#[derive(Clone,Copy)]
struct Clock { dialect:Dialect, frames:Option<f64>, ticks:Option<f64>, subframes:f64 }
fn number(s:&str)->Option<f64> {
    if s.is_empty() || !s.bytes().all(|c|c.is_ascii_digit()||c==b'.') {return None}
    let n=s.parse::<f64>().ok()?;
    (n.is_finite() && n>=0. && n<=86_400_000.).then_some(n)
}
fn positive(s:&str)->Option<f64> {number(s).filter(|n|*n>0.)}
impl Clock {
    fn new(root:&Node,dialect:Dialect)->Option<Self> {
        if root.attr("timeBase").is_some_and(|s|s!="media") {return None}
        let frames=match root.attr("frameRate"){Some(s)=>Some(positive(s)?),None=>None};
        let frames=if let Some(m)=root.attr("frameRateMultiplier") {
            let parts:Vec<_>=m.split_whitespace().collect();
            if parts.len()!=2 {return None}
            Some(frames?*positive(parts[0])?/positive(parts[1])?)
        }else{frames};
        let subframes=match root.attr("subFrameRate"){Some(s)=>positive(s)?,None=>1.};
        let ticks=match root.attr("tickRate"){Some(s)=>Some(positive(s)?),None=>None};
        Some(Self{dialect,frames,ticks,subframes})
    }
    // Clock expressions in music TTML are absolute media positions.
    // TTML offset expressions (e.g. 250ms) are relative to the parent.
    fn value(self,s:&str)->Option<(Duration,bool)> {
        let s=s.trim();
        let parts:Vec<_>=s.split(':').collect();
        let (secs,absolute)=match parts.as_slice() {
            [m,s] => (number(m)?*60.+number(s).filter(|v|*v<60.)?,true),
            [h,m,s] => (number(h)?*3600.+number(m).filter(|v|*v<60.)?*60.+number(s).filter(|v|*v<60.)?,true),
            [h,m,s,f] => {
                let rate=self.frames?;
                let (f,sub)=f.split_once('.').unwrap_or((f,"0"));
                let frame=number(f)?+number(sub)?/self.subframes;
                if frame>=rate {return None}
                (number(h)?*3600.+number(m).filter(|v|*v<60.)?*60.+number(s).filter(|v|*v<60.)?+frame/rate,true)
            }
            [s] => {
                if let Some(n)=s.strip_suffix("ms"){(number(n)?/1000.,false)}
                else if let Some(n)=s.strip_suffix('s'){(number(n)?,false)}
                else if let Some(n)=s.strip_suffix('m'){(number(n)?*60.,false)}
                else if let Some(n)=s.strip_suffix('h'){(number(n)?*3600.,false)}
                else if let Some(n)=s.strip_suffix('f'){(number(n)?/self.frames?,false)}
                else if let Some(n)=s.strip_suffix('t'){(number(n)?/self.ticks?,false)}
                else if matches!(self.dialect,Dialect::Music){(number(s)?,true)}
                else{return None}
            }
            _=>return None
        };
        if secs>86_400. {return None}
        Some((Duration::try_from_secs_f64(secs).ok()?,absolute))
    }
}
#[derive(Clone,Copy,Default)]
struct Bounds { begin:Option<Duration>, end:Option<Duration> }
impl Bounds {
    fn at(self,node:&Node,clock:Clock)->Option<Self> {
        if node.attr("timeContainer").is_some_and(|s|s!="par"){return None}
        let anchor=self.begin.unwrap_or_default();
        let pos=|s:&str|->Option<Duration>{let (v,abs)=clock.value(s)?;if abs{Some(v)}else{anchor.checked_add(v)}};
        let begin=match node.attr("begin"){Some(s)=>Some(pos(s)?),None=>self.begin};
        let mut end=match node.attr("end"){Some(s)=>Some(pos(s)?),None=>self.end};
        if let Some(dur)=node.attr("dur"){
            let value=begin.unwrap_or_default().checked_add(clock.value(dur)?.0)?;
            end=Some(end.map_or(value,|e|e.min(value)));
        }
        if let Some(p)=self.end {end=Some(end.map_or(p,|e|e.min(p)))}
        if begin.zip(self.begin).is_some_and(|(b,p)|b<p)||begin.zip(end).is_some_and(|(b,e)|e<=b){return None}
        Some(Self{begin,end})
    }
}
fn role(n:&Node)->&str {n.attr("role").unwrap_or("")}
fn background(n:&Node)->bool {matches!(role(n),"x-bg"|"background"|"x-background")}
fn annotation(n:&Node)->bool {matches!(role(n),"x-translation"|"x-transliteration"|"x-romanization"|"translation"|"transliteration"|"romanization")}
fn quality(n:&Node,parent:TimingGranularity)->TimingGranularity {
    if matches!(role(n),"x-syllable"|"syllable"){return TimingGranularity::Syllable}
    match n.attr("timing").unwrap_or("").to_ascii_lowercase().as_str(){
        "word"=>TimingGranularity::Word,"syllable"=>TimingGranularity::Syllable,_=>parent
    }
}
fn text_add(s:&mut String,raw:&str) {
    for c in raw.chars(){
        if matches!(c,' '|'\t'|'\r'|'\n') {
            if !s.is_empty()&&!s.ends_with(' '){s.push(' ')}
        }else{s.push(c)}
    }
}
fn text_only(n:&Node,s:&mut String){
    for c in &n.children {match c {Child::Text(t)=>text_add(s,t), Child::Element(n) if !annotation(n)&&!background(n)=>text_only(n,s),_=>{}}}
}
struct Parse { clock:Clock, lines:Vec<TimedLyricLine>, group:u64, limit:Duration }
impl Parse {
    fn content(&mut self,n:&Node,line:&mut TimedLyricLine,bounds:Bounds,q:TimingGranularity)->Option<()>{
        for child in &n.children {
            match child {
                Child::Text(t)=>text_add(&mut line.text,t),
                Child::Element(c) if annotation(c)=>{},
                Child::Element(c) if background(c)=>self.paragraph(c,bounds,q,line.voice.as_deref(),true,line.group?)?,
                Child::Element(c) if c.name=="br"=>text_add(&mut line.text," "),
                Child::Element(c) if c.name=="span"=>{
                    let start=line.text.len();
                    let prior=line.spans.len();
                    let qq=quality(c,q);
                    if let Some(b)=bounds.at(c,self.clock) {
                        self.content(c,line,b,qq)?;
                        if c.attr("begin").is_some() && prior==line.spans.len() {
                            if let Some(time)=b.begin {
                                let slice=&line.text[start..];
                                let a=start+slice.len()-slice.trim_start().len();
                                let z=start+slice.trim_end().len();
                                if a<z {line.spans.push(TimedLyricSpan{text_range:a..z,start:time,end:if c.attr("end").is_some()||c.attr("dur").is_some(){b.end}else{None},granularity:qq});}
                            }
                        }
                    }else{text_only(c,&mut line.text)}
                }
                Child::Element(_)=>{}
            }
        }
        Some(())
    }
    fn paragraph(&mut self,n:&Node,parent:Bounds,q:TimingGranularity,voice:Option<&str>,bg:bool,group:u64)->Option<()>{
        let Some(bounds)=parent.at(n,self.clock) else{return Some(())};
        let mut line=TimedLyricLine{background:bg,voice:n.attr("agent").or(voice).filter(|s|s.len()<=128).map(str::to_owned),group:Some(group),..Default::default()};
        self.content(n,&mut line,bounds,quality(n,q))?;
        let Some(start)=(if n.attr("begin").is_some(){bounds.begin}else{line.spans.first().map(|s|s.start)}) else{return Some(())};
        line.start=start;
        line.end=if n.attr("end").is_some()||n.attr("dur").is_some(){bounds.end}else{None};
        line.text.truncate(line.text.trim_end().len());
        if line.start>self.limit || line.end.is_some_and(|e|e>self.limit)
            || line.spans.iter().any(|s|s.start>self.limit||s.end.is_some_and(|e|e>self.limit)) {return None}
        if self.lines.len()>=16_384{return None}
        self.lines.push(line);
        Some(())
    }
    fn walk(&mut self,n:&Node,parent:Bounds,q:TimingGranularity,voice:Option<&str>)->Option<()>{
        let voice=n.attr("agent").or(voice);
        let q=quality(n,q);
        if n.name=="p"{
            self.group+=1;
            return self.paragraph(n,parent,q,voice,background(n),self.group)
        }
        let bounds=parent.at(n,self.clock)?;
        for c in n.elements().filter(|n|matches!(n.name.as_str(),"body"|"div"|"p")){
            self.walk(c,bounds,q,voice)?;
        }
        Some(())
    }
}
fn voices(n:&Node,out:&mut TimedLyrics) {
    if n.name=="agent" {
        if let Some(id)=n.attr("id").filter(|s|s.len()<=128) {
            let mut name=String::new();
            for child in n.elements().filter(|n|n.name=="name"){text_only(child,&mut name);}
            out.voices.insert(id.to_owned(),LyricsVoice{name,kind:n.attr("type").unwrap_or("").into()});
        }
    }
    for n in n.elements(){voices(n,out)}
}
pub(super) fn parse(xml:&str,limit:Duration,dialect:Dialect)->Option<TimedLyrics>{
    let root=tree(xml)?;
    let clock=Clock::new(&root,dialect)?;
    let mut parser=Parse{clock,lines:vec![],group:0,limit};
    parser.walk(&root,Bounds::default(),TimingGranularity::Segment,None)?;
    let mut data=TimedLyrics{lines:parser.lines,..Default::default()};
    for n in root.elements().filter(|n|n.name=="head"){voices(n,&mut data)}
    data.validated(limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn music(s:&str)->Option<TimedLyrics>{parse(s,Duration::from_secs(60),Dialect::Music)}
    #[test] fn unicode_spacing_background_and_nested_timing(){
        let t=music(r#"<tt xmlns:ttm="http://www.w3.org/ns/ttml#metadata" xmlns:itunes="urn:test" itunes:timing="Word"><head><metadata><ttm:agent xml:id="v1" type="person"><ttm:name>Fixture voice</ttm:name></ttm:agent></metadata></head><body><div><p begin="0:01.000" end="0:04.000" ttm:agent="v1"><span begin="0:01.000" end="0:02.000">Grüße</span> &amp; <span begin="0:02.000" end="0:03.000"><span ttm:role="x-syllable" begin="0:02.000" end="0:02.500">空</span><span ttm:role="x-syllable" begin="0:02.500" end="0:03.000">間</span></span><span ttm:role="x-bg" begin="0:03.000" end="0:04.000">背景</span></p></div></body></tt>"#).unwrap();
        assert_eq!(t.lines[0].text,"Grüße & 空間");
        assert_eq!(t.lines[0].spans.len(),3);
        assert_eq!(t.lines[0].span_text(&t.lines[0].spans[1]),Some("空"));
        assert_eq!(t.granularity,TimingGranularity::Syllable);
        assert!(t.lines[1].background);
        assert_eq!(t.lines[0].group,t.lines[1].group);
        assert_eq!(t.voices["v1"].name,"Fixture voice");
    }
    #[test] fn local_offsets_and_duration(){
        let t=parse(r#"<tt><body begin="1s"><div><p begin="500ms" dur="2s"><span begin="250ms" dur="250ms">x</span> <span begin="1s" dur="500ms">y</span></p></div></body></tt>"#,Duration::from_secs(60),Dialect::Local).unwrap();
        assert_eq!(t.lines[0].start,Duration::from_millis(1500));
        assert_eq!(t.lines[0].spans[0].start,Duration::from_millis(1750));
        assert_eq!(t.lines[0].spans[0].end,Some(Duration::from_millis(2000)));
        assert_eq!(t.granularity,TimingGranularity::Segment);
    }
    #[test] fn explicit_frame_ticks_and_unknown_end(){
        let t=music(r#"<tt xmlns:ttp="http://www.w3.org/ns/ttml#parameter" ttp:frameRate="25" ttp:tickRate="100"><body><p begin="00:00:01:12"><span begin="10t">one</span> <span begin="1s" dur="10f">two</span></p></body></tt>"#).unwrap();
        let line=&t.lines[0];
        assert_eq!(line.start,Duration::from_millis(1480));
        assert_eq!(line.end,None);
        assert_eq!(line.spans[0].start,Duration::from_millis(1580));
        assert_eq!(line.spans[0].end,None);
        assert_eq!(line.spans[1].end,Some(Duration::from_millis(2880)));
    }
    #[test] fn refuses_dtd_unknown_entities_malformed_and_out_of_range(){
        for s in [r#"<!DOCTYPE tt SYSTEM "file:///etc/passwd"><tt/>"#,
            "<tt><body><p begin=\"1s\">&bogus;</p></body></tt>",
            "<tt><body><p begin=\"1s\">x</body></tt>",
            "<tt><body><p begin=\"61s\">x</p></body></tt>",
            "<tt><body timeContainer=\"seq\"><p begin=\"1s\">x</p></body></tt>"] {assert!(music(s).is_none(),"{s}");}
        assert!(music(&"x".repeat(MAX_BYTES+1)).is_none());
        assert!(music(&format!("<tt>{}{}</tt>","<div>".repeat(60),"</div>".repeat(60))).is_none());
    }
}
