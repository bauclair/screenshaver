// SPDX-License-Identifier: GPL-3.0-or-later
//! Opt-in public API adapters. No bundled credentials, scraping or alternate
//! unauthorized fetch paths. Unison requires complete linked attribution.
use super::{TrackInformation,ResolvedLyrics,ProviderOutcome,LookupContext,track_limit,
    match_confidence,decode_response,ttml,timing,settings};
use serde::Deserialize;
use std::{sync::{Mutex,OnceLock},time::{Duration,Instant}};

const BETTER_URL:&str="https://api.betterlyrics.org/getLyrics";
const UNISON_URL:&str="https://unison.betterlyrics.org/lyrics";
const UNISON_HOME:&str="https://unison.betterlyrics.org";
const MIN_MATCH_SCORE:f64=0.85;
fn valid_video_id(id:&str)->bool{
    id.len()==11&&id.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'_'|b'-'))
}
fn video_id(track:&TrackInformation)->Option<String>{
    let url=reqwest::Url::parse(track.media_url.as_deref()?).ok()?;
    if !matches!(url.scheme(),"https"|"http")||!url.username().is_empty()||url.password().is_some(){return None}
    let id=match url.host_str()?{
        "youtube.com"|"www.youtube.com"|"music.youtube.com"|"m.youtube.com" if url.path()=="/watch"=>{
            let mut ids=url.query_pairs().filter(|(k,_)|k=="v");
            let id=ids.next()?.1.into_owned();
            if ids.next().is_some(){return None}
            id
        }
        "youtu.be"=>url.path().strip_prefix('/')?.to_owned(),
        _=>return None
    };
    valid_video_id(&id).then_some(id)
}
fn query(track:&TrackInformation,unison:bool)->Vec<(&'static str,String)>{
    if unison {
        if let Some(id)=video_id(track){return vec![("v",id)]}
        let mut q=vec![("song",track.identity.title.clone()),("artist",track.identity.artist.clone()),
            ("duration",track.duration.as_secs_f64().round().to_string())];
        if !track.identity.album.trim().is_empty(){q.push(("album",track.identity.album.clone()))}
        q
    }else{
        let mut q=vec![("s",track.identity.title.clone()),("a",track.identity.artist.clone()),
            ("al",track.identity.album.clone()),("d",track.duration.as_secs_f64().round().to_string())];
        if let Some(id)=video_id(track){q.push(("v",id))}
        q
    }
}
fn queryable(track:&TrackInformation)->bool{
    !track.identity.title.trim().is_empty()&&!track.identity.artist.trim().is_empty()
        && track.duration>Duration::ZERO
        && [&track.identity.title,&track.identity.artist,&track.identity.album].iter().all(|s|s.len()<=1024)
}
#[derive(Deserialize)]
struct BetterResponse { ttml:String, score:Option<f64> }
fn normalize_better(track:&TrackInformation,response:BetterResponse)->Option<ResolvedLyrics>{
    // The documented API does not echo recording metadata. Only use its
    // exact metadata lookup; a cached answer may omit confidence. Such an
    // answer never outranks independently verified recording metadata.
    if !queryable(track) || response.score.is_some_and(|s|!s.is_finite()||!(MIN_MATCH_SCORE..=1.).contains(&s)){return None}
    let mut t=ttml::parse(&response.ttml,track_limit(track),ttml::Dialect::Music)?;
    t.source="Better Lyrics".into();
    t.attribution=timing::LyricsAttribution{name:"Better Lyrics".into(),url:"https://betterlyrics.org".into(),..Default::default()};
    let mut r=ResolvedLyrics::from_timing(t);
    r.match_confidence=2+u8::from(!track.identity.album.trim().is_empty())+u8::from(response.score.is_some()||video_id(track).is_some());
    Some(r)
}

#[derive(Deserialize)]
struct UnisonResponse { success:bool, data:Option<UnisonData> }
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct UnisonData {
    video_id:String,song:String,artist:String,#[serde(default)] album:String,
    #[serde(default)] duration:Option<f64>,#[serde(default)] isrc:Option<String>,
    format:String,lyrics:String,#[serde(default)] confidence:String,submitter:Option<Submitter>,
}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Submitter { display_name:String,key_id:String }
fn fold(s:&str)->String{s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()}
fn artist_match(a:&str,b:&str)->bool{
    let a=fold(a);let b=fold(b);
    !a.is_empty()&&!b.is_empty()&&(a==b||a.split(',').any(|a|b.split(',').any(|b|a.trim()==b.trim()&&!a.trim().is_empty())))
}
fn normalize_unison(track:&TrackInformation,response:UnisonResponse)->Option<ResolvedLyrics>{
    if !response.success||!queryable(track){return None}
    let d=response.data?;
    if !valid_video_id(&d.video_id)||fold(&d.song)!=fold(&track.identity.title)||!artist_match(&d.artist,&track.identity.artist){return None}
    let exact=video_id(track);
    if exact.as_ref().is_some_and(|id|id!=&d.video_id){return None}
    let album_match=!d.album.trim().is_empty()&&!track.identity.album.trim().is_empty()&&fold(&d.album)==fold(&track.identity.album);
    if !d.album.trim().is_empty()&&!track.identity.album.trim().is_empty()&&!album_match{return None}
    let duration_match=if let Some(n)=d.duration{
        if !n.is_finite()||n<=0.||(n-track.duration.as_secs_f64()).abs()>8.{return None}
        true
    }else{false};
    // Reject uncorroborated title/artist matches (e.g. live vs studio).
    if exact.is_none()&&!album_match&&!duration_match{return None}
    if d.confidence=="low"&&exact.is_none(){return None}
    let contributor=d.submitter?;
    if contributor.display_name.trim().is_empty()||contributor.display_name.len()>256||contributor.display_name.chars().any(char::is_control)
        ||contributor.key_id.is_empty()||contributor.key_id.len()>128
        ||!contributor.key_id.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'-'|b'_')){return None}
    let mut t=match d.format.as_str(){
        "ttml"=>ttml::parse(&d.lyrics,track_limit(track),ttml::Dialect::Music)?,
        "lrc"=>timing::parse_lrc(&d.lyrics,track_limit(track)).ok()?,
        _=>return None
    };
    t.source="Unison".into();
    t.isrc=d.isrc.filter(|s|s.len()<=16&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'));
    t.attribution=timing::LyricsAttribution{
        name:"Unison".into(),text:"Lyrics from Unison".into(),url:format!("{UNISON_HOME}/song/{}",d.video_id),
        contributor:contributor.display_name,contributor_url:format!("{UNISON_HOME}/curator/{}",contributor.key_id)
    };
    super::presentation::validated_credits(&t.attribution)?;
    let mut r=ResolvedLyrics::from_timing(t);
    r.match_confidence=if exact.is_some(){5}else{
        match_confidence(track,&d.song,&d.artist,&d.album,d.duration.unwrap_or(0.))
    };
    Some(r)
}
fn client()->Result<&'static reqwest::blocking::Client,String>{
    static CLIENT:OnceLock<Result<reqwest::blocking::Client,String>>=OnceLock::new();
    CLIENT.get_or_init(||reqwest::blocking::Client::builder()
        .user_agent(concat!("Screenshaver/",env!("CARGO_PKG_VERSION")," lyrics"))
        .redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(2))
        .build().map_err(|_|"Unable to initialize lyrics HTTPS client".into())).as_ref().map_err(Clone::clone)
}
fn cooldown(unison:bool)->&'static Mutex<Option<Instant>>{
    static BETTER:Mutex<Option<Instant>>=Mutex::new(None);
    static UNISON:Mutex<Option<Instant>>=Mutex::new(None);
    if unison{&UNISON}else{&BETTER}
}
fn fetch<T:serde::de::DeserializeOwned>(track:&TrackInformation,context:&LookupContext,unison:bool)->Result<Option<T>,String>{
    let (id,name,url)=if unison{("unison","Unison",UNISON_URL)}else{("better_lyrics","Better Lyrics",BETTER_URL)};
    if !settings::supported(id)||!context.permits(id){return Err(format!("{name}: disabled or obsolete"))}
    if !queryable(track){return Ok(None)}
    if cooldown(unison).lock().map_err(|_|format!("{name}: cooldown unavailable"))?.is_some_and(|until|Instant::now()<until){
        return Err(format!("{name}: temporarily rate limited"))
    }
    let response=client()?.get(url).query(&query(track,unison)).timeout(context.timeout()?).send()
        .map_err(|e|format!("{name}: request failed: {}",e.without_url()))?;
    let status=response.status();
    if status==reqwest::StatusCode::NOT_FOUND||(!unison&&status==reqwest::StatusCode::UNAUTHORIZED){return Ok(None)}
    if status.as_u16()==429 || status.as_u16()==503 {
        let seconds=response.headers().get(reqwest::header::RETRY_AFTER).and_then(|h|h.to_str().ok())
            .and_then(|s|s.parse::<u64>().ok()).unwrap_or(60).clamp(1,86_400);
        if let Ok(mut limit)=cooldown(unison).lock(){*limit=Some(Instant::now()+Duration::from_secs(seconds))}
    }
    if !status.is_success(){return Err(format!("{name}: HTTP status {status}"))}
    if !context.permits(id){return Err(format!("{name}: obsolete lookup"))}
    decode_response(response,name).map(Some)
}
pub(super) fn retrieve_better(track:&TrackInformation,context:&LookupContext)->ProviderOutcome{
    match fetch(track,context,false){
        Ok(Some(r))=>normalize_better(track,r).map_or(ProviderOutcome::Miss,ProviderOutcome::Found),
        Ok(None)=>ProviderOutcome::Miss,Err(e)=>ProviderOutcome::Unavailable(e)
    }
}
pub(super) fn retrieve_unison(track:&TrackInformation,context:&LookupContext)->ProviderOutcome{
    // Keep the readiness gate in case a future renderer lacks attribution.
    // The fetch helper independently checks this same gate.
    if !settings::UNISON_CREDITS_READY{return ProviderOutcome::Miss}
    match fetch(track,context,true){
        Ok(Some(r))=>normalize_unison(track,r).map_or(ProviderOutcome::Miss,ProviderOutcome::Found),
        Ok(None)=>ProviderOutcome::Miss,Err(e)=>ProviderOutcome::Unavailable(e)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::TrackIdentity;
    fn track()->TrackInformation{
        TrackInformation{art_url:None,media_url:None,duration:Duration::from_secs(60),identity:TrackIdentity{title:"Fixture track".into(),artist:"Fixture artist".into(),album:"Fixture album".into(),duration_milliseconds:60000}}
    }
    const TTML:&str=r#"<tt><body><p begin="00:01.000" end="00:02.000"><span begin="00:01.000" end="00:02.000">Fixture</span></p></body></tt>"#;
    #[test] fn better_cache_and_score(){
        let t=track();
        let r=normalize_better(&t,BetterResponse{ttml:TTML.into(),score:None}).unwrap();
        assert_eq!(r.source,"Better Lyrics");assert_eq!(r.match_confidence,3);
        assert_eq!(r.timed_lyrics.unwrap().primary.granularity,timing::TimingGranularity::Segment);
        assert!(normalize_better(&t,BetterResponse{ttml:TTML.into(),score:Some(0.5)}).is_none());
        assert_eq!(query(&t,false).iter().map(|(k,_)|*k).collect::<Vec<_>>(),vec!["s","a","al","d"]);
    }
    #[test] fn exact_video_id_requires_known_host(){
        let mut t=track();
        t.media_url=Some("https://music.youtube.com/watch?v=AbcDEF123_-".into());
        assert_eq!(video_id(&t).as_deref(),Some("AbcDEF123_-"));
        assert_eq!(query(&t,true),vec![("v","AbcDEF123_-".into())]);
        t.media_url=Some("https://youtube.com.example.invalid/watch?v=AbcDEF123_-".into());
        assert!(video_id(&t).is_none());
    }
    #[test] fn unison_match_and_linked_attribution(){
        let make=||UnisonResponse{success:true,data:Some(UnisonData{video_id:"AbcDEF123_-".into(),song:"Fixture track".into(),
            artist:"Fixture artist, Guest".into(),album:"Fixture album".into(),duration:Some(60.),isrc:None,format:"ttml".into(),
            lyrics:TTML.into(),confidence:"high".into(),submitter:Some(Submitter{display_name:"Test contributor".into(),key_id:"fixture-key".into()})})};
        let result=normalize_unison(&track(),make()).unwrap();let timing=result.timed_lyrics.unwrap();
        assert_eq!(timing.primary.attribution.url,"https://unison.betterlyrics.org/song/AbcDEF123_-");
        assert_eq!(timing.primary.attribution.contributor_url,"https://unison.betterlyrics.org/curator/fixture-key");
        let mut r=make();r.data.as_mut().unwrap().submitter=None;assert!(normalize_unison(&track(),r).is_none());
        let mut r=make();r.data.as_mut().unwrap().duration=Some(99.);assert!(normalize_unison(&track(),r).is_none());
        let mut r=make();r.data.as_mut().unwrap().album="Other album".into();assert!(normalize_unison(&track(),r).is_none());
        let mut r=make();r.data.as_mut().unwrap().format="plain".into();assert!(normalize_unison(&track(),r).is_none());
    }
    #[test] fn json_contracts_and_gate(){
        let r:UnisonResponse=serde_json::from_str(r#"{"success":true,"data":{"videoId":"AbcDEF123_-","song":"Fixture track","artist":"Fixture artist","album":"Fixture album","format":"lrc","syncType":"linesync","lyrics":"[00:01]fixture","submitter":{"displayName":"Fixture","keyId":"fixture"}}}"#).unwrap();
        assert!(normalize_unison(&track(),r).is_some());
        assert!(settings::supported("unison"));
        assert!(settings::known_provider("unison"));
    }
}
