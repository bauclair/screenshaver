//! Streaming H.264/MP4 encoding for Maker. No shell commands or runtime
//! multimedia executables; one RGBA frame and one YUV frame are reused.
use openh264::{OpenH264API, Timestamp};
use openh264::encoder::{BitRate, Encoder, EncoderConfig, FrameRate, IntraFramePeriod,
    Profile, RateControlMode, VuiConfig, Complexity};
use openh264::formats::{RgbaSliceU8, YUVBuffer};
use std::io::{BufWriter, Write};
use std::fs::File;

pub(super) const FPS: u32 = 30;
pub(super) const WIDTH: usize = 1280;
pub(super) const HEIGHT: usize = 720;
const TIMESCALE: u32 = 90_000;
const TICKS: u32 = TIMESCALE / FPS;
pub(super) const MIN_SECONDS: u32 = 5;
pub(super) const MAX_SECONDS: u32 = 30;
pub(super) const DEFAULT_SECONDS: u32 = 10;

pub(super) fn frame_count(seconds: u32) -> Result<u32, String> {
    if !(MIN_SECONDS..=MAX_SECONDS).contains(&seconds) {
        return Err("MP4 duration outside 5–30 seconds".into());
    }
    Ok(seconds * FPS)
}

pub(super) struct Video {
    encoder: Encoder,
    muxer: mp4::Mp4Writer<BufWriter<File>>,
    yuv: YUVBuffer,
    next: u32,
    parameter_sets: Option<(Vec<u8>, Vec<u8>)>,
}

impl Video {
    pub(super) fn new(file: File) -> Result<Self, String> {
        let config = EncoderConfig::new()
            .bitrate(BitRate::from_bps(6_000_000))
            .max_frame_rate(FrameRate::from_hz(FPS as f32))
            .rate_control_mode(RateControlMode::Bitrate)
            .skip_frames(false)
            .profile(Profile::Baseline)
            .complexity(Complexity::Medium)
            .intra_frame_period(IntraFramePeriod::from_num_frames(2 * FPS))
            .num_threads(2)
            // The crate's RGBA → YUV converter uses limited-range BT.601.
            .vui(VuiConfig::bt601());
        let encoder = Encoder::with_api_config(OpenH264API::from_source(), config)
            .map_err(|e| e.to_string())?;
        let brands = ["isom", "iso2", "avc1", "mp41"].iter()
            .map(|s| s.parse().map_err(|e: mp4::Error| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let config = mp4::Mp4Config {
            major_brand: brands[0], minor_version: 512, compatible_brands: brands,
            timescale: TIMESCALE,
        };
        let muxer = mp4::Mp4Writer::write_start(BufWriter::new(file), &config)
            .map_err(|e| e.to_string())?;
        Ok(Self { encoder, muxer, yuv: YUVBuffer::new(WIDTH, HEIGHT),
            next: 0, parameter_sets: None })
    }

    pub(super) fn write_frame(&mut self, rgba: &[u8]) -> Result<(), String> {
        if rgba.len() != WIDTH * HEIGHT * 4 {
            return Err("Incorrect MP4 frame size".into());
        }
        self.yuv.read_rgba8(RgbaSliceU8::new(rgba, (WIDTH, HEIGHT)));
        // Use absolute timestamps, not wall-clock time or accumulated rounded durations.
        let bitstream = self.encoder.encode_at(&self.yuv,
            Timestamp::from_millis(u64::from(self.next) * 1000 / u64::from(FPS)))
            .map_err(|e| e.to_string())?;
        let mut sps = None;
        let mut pps = None;
        let mut sample = Vec::new();
        let mut has_vcl = false;
        let mut idr = false;
        for index in 0..bitstream.num_layers() {
            let layer = bitstream.layer(index).ok_or("Missing H.264 layer")?;
            for n in 0..layer.nal_count() {
                let nal = layer.nal_unit(n).ok_or("Missing H.264 NAL unit")?;
                let nal = nal.strip_prefix(&[0, 0, 0, 1])
                    .or_else(|| nal.strip_prefix(&[0, 0, 1]))
                    .ok_or("H.264 NAL missing Annex B prefix")?;
                let kind = nal.first().ok_or("Empty H.264 NAL unit")? & 31;
                // avc1 requires parameter sets in the track header, not samples.
                match kind {
                    7 => { sps = Some(nal.to_vec()); continue; }
                    8 => { pps = Some(nal.to_vec()); continue; }
                    1..=5 => { has_vcl = true; idr |= kind == 5; }
                    _ => {}
                }
                let length = u32::try_from(nal.len()).map_err(|e| e.to_string())?;
                sample.extend_from_slice(&length.to_be_bytes());
                sample.extend_from_slice(nal);
            }
        }
        if !has_vcl || (self.next == 0 && !idr) {
            return Err("H.264 encoder did not produce the required video frame".into());
        }
        if let Some((old_sps, old_pps)) = &self.parameter_sets {
            if sps.as_ref().is_some_and(|new| new != old_sps)
                || pps.as_ref().is_some_and(|new| new != old_pps) {
                return Err("H.264 configuration changed during export".into());
            }
        } else {
            let sps = sps.ok_or("H.264 encoder omitted SPS")?;
            let pps = pps.ok_or("H.264 encoder omitted PPS")?;
            let mut track = mp4::TrackConfig::from(mp4::AvcConfig {
                width: WIDTH as u16, height: HEIGHT as u16,
                seq_param_set: sps.clone(), pic_param_set: pps.clone(),
            });
            track.timescale = TIMESCALE;
            self.muxer.add_track(&track).map_err(|e| e.to_string())?;
            self.parameter_sets = Some((sps, pps));
        }
        self.muxer.write_sample(1, &mp4::Mp4Sample {
            start_time: u64::from(self.next) * u64::from(TICKS),
            duration: TICKS, rendering_offset: 0, is_sync: idr, bytes: sample.into(),
        }).map_err(|e| e.to_string())?;
        self.next += 1;
        Ok(())
    }

    pub(super) fn finish(mut self, expected: u32) -> Result<(), String> {
        if self.next != expected || expected == 0 {
            return Err("Incorrect MP4 video frame count".into());
        }
        self.muxer.write_end().map_err(|e| e.to_string())?;
        let mut file = self.muxer.into_writer();
        file.flush().map_err(|e| e.to_string())?;
        file.get_ref().sync_all().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duration_bounds_and_default() {
        assert_eq!(frame_count(MIN_SECONDS).unwrap(), 150);
        assert_eq!(frame_count(DEFAULT_SECONDS).unwrap(), 300);
        assert_eq!(frame_count(MAX_SECONDS).unwrap(), 900);
        assert!(frame_count(4).is_err());
        assert!(frame_count(31).is_err());
    }
}
