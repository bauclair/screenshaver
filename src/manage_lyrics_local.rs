// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact, bounded read-only sidecar and configured directory lookup.
use super::{TrackInformation, ResolvedLyrics, track_limit, timing, settings::LocalPreference};
use std::{fs, io::Read, os::unix::fs::{MetadataExt, OpenOptionsExt}, path::{Path,PathBuf}};

const MAX_BYTES:u64=2*1024*1024;
fn local_file(url: &str) -> Option<PathBuf> {
    // The already-linked URL parser handles percent escapes and local hosts.
    let url = reqwest::Url::parse(url).ok()?;
    if url.scheme() != "file" || url.query().is_some() || url.fragment().is_some() { return None; }
    let path = url.to_file_path().ok()?;
    if !path.is_absolute() || path.file_name().is_none() { return None; }
    Some(path)
}
fn safe_component(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 240 && !value.contains(['/', '\\', '\0'])
        && !matches!(value, "." | "..")
}
fn candidates(track: &TrackInformation, pref: &LocalPreference) -> Vec<PathBuf> {
    if !pref.enabled { return vec![]; }
    let mut paths=Vec::new();
    if let Some(media)=track.media_url.as_deref().and_then(local_file) {
        for ext in ["ttml","lrc"] {
            let sidecar=media.with_extension(ext);
            if sidecar!=media { paths.push(sidecar); }
        }
    }
    if let Some(dir)=pref.directory.as_ref().filter(|p| p.is_absolute()) {
        let artist=track.identity.artist.trim();
        let title=track.identity.title.trim();
        // Do not search by title alone; different artists can share a title.
        if safe_component(artist) && safe_component(title) {
            for ext in ["ttml","lrc"] {
                let name=format!("{artist} - {title}.{ext}");
                if name.len()<=255 {
                    let path=dir.join(name);
                    if !paths.contains(&path) { paths.push(path); }
                }
            }
        }
    }
    paths
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LocalStamp(Vec<(PathBuf, Option<(u64,u64,u64,i64,i64,i64,i64)>)>);
pub(super) fn stamp(track: &TrackInformation, pref: &LocalPreference) -> LocalStamp {
    LocalStamp(candidates(track,pref).into_iter().map(|path| {
        let stamp=fs::symlink_metadata(&path).ok().filter(|m| m.is_file())
            .map(|m| (m.dev(),m.ino(),m.len(),m.mtime(),m.mtime_nsec(),m.ctime(),m.ctime_nsec()));
        (path,stamp)
    }).collect())
}
fn read(path:&Path, track:&TrackInformation) -> Option<ResolvedLyrics> {
    let file=fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path).ok()?;
    let meta=file.metadata().ok()?;
    if !meta.is_file() || meta.len()>MAX_BYTES { return None; }
    let mut bytes=Vec::new();
    file.take(MAX_BYTES+1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64>MAX_BYTES { return None; }
    let text=std::str::from_utf8(&bytes).ok()?;
    let is_ttml=path.extension().is_some_and(|ext|ext=="ttml");
    let mut timed=if is_ttml{super::ttml::parse(text,track_limit(track),super::ttml::Dialect::Local)?}
        else{timing::parse_lrc(text,track_limit(track)).ok()?};
    timed.source=if is_ttml{"Local TTML"}else{"Local LRC"}.into();
    Some(ResolvedLyrics::from_timing(timed))
}
pub(super) fn lookup(track:&TrackInformation,pref:&LocalPreference)->Option<ResolvedLyrics> {
    // Never persist local results in the online cache. Re-read when selected.
    candidates(track,pref).iter().find_map(|p| read(p,track))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    fn track()->TrackInformation {
        TrackInformation{art_url:None,media_url:Some("file:///tmp/Synthetic%20track.flac".into()),
            identity:super::super::TrackIdentity {title:"Synthetic track".into(),artist:"Fixture".into(),album:"Tests".into(),duration_milliseconds:60000},
            duration:Duration::from_secs(60)}
    }
    #[test] fn file_urls_and_directory_names_are_bounded() {
        assert_eq!(local_file("file:///a%20b/test.flac"),Some("/a b/test.flac".into()));
        assert!(local_file("https://example.invalid/test.flac").is_none());
        assert!(local_file("file://otherhost/test.flac").is_none());
        assert!(local_file("file:///tmp/test.flac?query=1").is_none());
        let mut t=track();
        let pref=LocalPreference{enabled:true,directory:Some("/lyrics".into())};
        assert_eq!(candidates(&t,&pref),vec![PathBuf::from("/tmp/Synthetic track.ttml"),PathBuf::from("/tmp/Synthetic track.lrc"),PathBuf::from("/lyrics/Fixture - Synthetic track.ttml"),PathBuf::from("/lyrics/Fixture - Synthetic track.lrc")]);
        t.identity.title="../unsafe".into();
        assert_eq!(candidates(&t,&pref).len(),2);
    }
    #[test] fn sidecar_wins_and_changes_refresh() {
        let dir=std::env::temp_dir().join(format!("screenshaver-local-lyrics-{}",std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut t=track();
        t.media_url=Some(reqwest::Url::from_file_path(dir.join("Synthetic track.flac")).unwrap().to_string());
        let pref=LocalPreference{enabled:true,directory:Some(dir.clone())};
        let other=dir.join("Fixture - Synthetic track.lrc");
        fs::write(&other,"[00:01]directory fixture").unwrap();
        assert_eq!(lookup(&t,&pref).unwrap().lines[0].text,"directory fixture");
        let previous=stamp(&t,&pref);
        let nearby=dir.join("Synthetic track.lrc");
        fs::write(&nearby,"[00:01]<00:01>sidecar<00:02>").unwrap();
        assert_ne!(stamp(&t,&pref),previous);
        assert_eq!(lookup(&t,&pref).unwrap().lines[0].text,"sidecar");
        let ttml=dir.join("Synthetic track.ttml");
        fs::write(&ttml,r#"<tt><body><p begin="1s" end="2s">TTML fixture</p></body></tt>"#).unwrap();
        assert_eq!(lookup(&t,&pref).unwrap().source,"Local TTML");
        fs::write(&ttml,"malformed XML").unwrap();
        assert_eq!(lookup(&t,&pref).unwrap().source,"Local LRC");
        fs::write(&nearby,"not synced").unwrap();
        assert_eq!(lookup(&t,&pref).unwrap().lines[0].text,"directory fixture");
        assert!(lookup(&t,&LocalPreference{enabled:false,directory:Some(dir.clone())}).is_none());
        let _=fs::remove_dir_all(dir);
    }
}
