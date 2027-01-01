// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only embedded cover extraction. This is called only by the album-art
//! worker after all higher-priority sources failed. No audio decoding.
use lofty::{
    config::ParseOptions,
    file::TaggedFileExt,
    picture::PictureType,
    probe::Probe,
};
use std::io::{self, BufReader, Read, Seek, SeekFrom};

// Bound aggregate underlying reads and seeks, in addition to Lofty's own
// per-item allocation limit and the caller's image size/decode limits.
// Seeking over audio data (MP4 mdat, for example) doesn't consume read budget.
const MAX_TAG_READ: usize = 32 * 1024 * 1024;
const MAX_TAG_SEEKS: usize = 32_768;
const MAX_PICTURE_ATTEMPTS: usize = 8;

struct BoundedReader<R> {
    inner: R,
    bytes_left: usize,
    seeks_left: usize,
}

impl<R> BoundedReader<R> {
    fn new(inner: R) -> Self {
        Self { inner, bytes_left: MAX_TAG_READ, seeks_left: MAX_TAG_SEEKS }
    }
}

impl<R: Read> Read for BoundedReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() { return Ok(0) }
        if self.bytes_left == 0 {
            return Err(io::Error::other("Embedded artwork read budget exhausted"))
        }
        let length = buf.len().min(self.bytes_left);
        let read = self.inner.read(&mut buf[..length])?;
        self.bytes_left -= read;
        Ok(read)
    }
}

impl<R: Seek> Seek for BoundedReader<R> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        if self.seeks_left == 0 {
            return Err(io::Error::other("Embedded artwork seek budget exhausted"))
        }
        self.seeks_left -= 1;
        self.inner.seek(position)
    }
}

/// Probe the actual container instead of trusting the file extension. Try
/// front covers before unspecified artwork, even across different tag types.
/// Don't substitute a back cover, artist photo, logo, or linked external URL.
/// The supplied decoder applies Screenshaver's usual image format and limits.
pub(super) fn extract<R: Read + Seek, T>(
    reader: R,
    max_picture_bytes: usize,
    mut decode: impl FnMut(&[u8]) -> Option<T>,
) -> Option<T> {
    let options = ParseOptions::new().read_properties(false).read_cover_art(true);
    let file = Probe::new(BufReader::new(BoundedReader::new(reader)))
        .guess_file_type().ok()?.options(options).read().ok()?;
    let mut attempts = 0;
    for picture_type in [PictureType::CoverFront, PictureType::Other] {
        for picture in file.tags().iter().flat_map(|tag| tag.pictures()) {
            if picture.pic_type() != picture_type { continue }
            let data = picture.data();
            if data.is_empty() || data.len() > max_picture_bytes { continue }
            if attempts == MAX_PICTURE_ATTEMPTS { return None }
            attempts += 1;
            if let Some(decoded) = decode(data) { return Some(decoded) }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    // The test parser doesn't decode images: small, distinct PNG-signature
    // payloads identify which cover was selected. Production runs the
    // full bounded image decoder.
    const FRONT: &[u8] = b"\x89PNG\r\n\x1a\nfront";
    const OTHER: &[u8] = b"\x89PNG\r\n\x1a\nother";
    const BACK: &[u8] = b"\x89PNG\r\n\x1a\nback";

    fn block(kind: u8, last: bool, bytes: &[u8], out: &mut Vec<u8>) {
        out.push(kind | if last { 128 } else { 0 });
        out.extend_from_slice(&(bytes.len() as u32).to_be_bytes()[1..]);
        out.extend_from_slice(bytes);
    }

    fn flac_picture(kind: u32, data: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&kind.to_be_bytes());
        bytes.extend_from_slice(&9u32.to_be_bytes());
        bytes.extend_from_slice(b"image/png");
        bytes.extend_from_slice(&0u32.to_be_bytes()); // description
        for number in [1u32, 1, 24, 0] { bytes.extend_from_slice(&number.to_be_bytes()); }
        bytes.extend_from_slice(&(data.len() as u32).to_be_bytes());
        bytes.extend_from_slice(data);
        bytes
    }

    fn flac(pictures: &[(u32, &[u8])]) -> Vec<u8> {
        let mut out = b"fLaC".to_vec();
        let mut streaminfo = [0u8; 34];
        streaminfo[0..2].copy_from_slice(&4096u16.to_be_bytes());
        streaminfo[2..4].copy_from_slice(&4096u16.to_be_bytes());
        // 44100 Hz, 2 channels, 16 bits, 0 samples (metadata-only fixture).
        let format = (44100u64 << 44) | (1u64 << 41) | (15u64 << 36);
        streaminfo[10..18].copy_from_slice(&format.to_be_bytes());
        block(0, pictures.is_empty(), &streaminfo, &mut out);
        for (i, (kind, data)) in pictures.iter().enumerate() {
            block(6, i + 1 == pictures.len(), &flac_picture(*kind, data), &mut out);
        }
        out
    }

    fn pick(pictures: &[(u32, &[u8])], limit: usize) -> Option<Vec<u8>> {
        extract(Cursor::new(flac(pictures)), limit, |data| Some(data.to_vec()))
    }

    #[test]
    fn embedded_prefers_front_cover_not_back_or_first_picture() {
        let pictures = [(4, BACK), (0, OTHER), (3, FRONT)];
        assert_eq!(pick(&pictures, 1024).as_deref(), Some(FRONT));
        assert_eq!(pick(&[(0, OTHER), (4, BACK)], 1024).as_deref(), Some(OTHER));
        assert!(pick(&[(4, BACK)], 1024).is_none());
    }

    #[test]
    fn embedded_invalid_front_tries_next_usable_cover() {
        let pictures = [(3, FRONT), (0, OTHER)];
        let result = extract(Cursor::new(flac(&pictures)), 1024, |data| {
            (data == OTHER).then(|| data.to_vec())
        });
        assert_eq!(result.as_deref(), Some(OTHER));
    }

    #[test]
    fn embedded_absent_oversized_or_malformed_cover_is_not_a_hit() {
        assert!(pick(&[], 1024).is_none());
        assert!(pick(&[(3, FRONT)], 4).is_none());
        assert!(extract(Cursor::new(b"not audio"), 1024, |data| Some(data.to_vec())).is_none());
        let mut truncated = flac(&[(3, FRONT)]);
        truncated.truncate(truncated.len() - 5);
        assert!(extract(Cursor::new(truncated), 1024, |data| Some(data.to_vec())).is_none());
    }

    #[test]
    fn embedded_metadata_reader_enforces_both_budgets() {
        let mut reader = BoundedReader { inner: Cursor::new([0u8; 20]), bytes_left: 3, seeks_left: 1 };
        let mut output = [0u8; 8];
        assert_eq!(reader.read(&mut output).unwrap(), 3);
        assert!(reader.read(&mut output).is_err());
        assert_eq!(reader.seek(SeekFrom::Start(0)).unwrap(), 0);
        assert!(reader.seek(SeekFrom::Start(0)).is_err());
    }
}
