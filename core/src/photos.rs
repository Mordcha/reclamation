use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ExtendedColorType, ImageEncoder, RgbImage};
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

pub struct PhotoStore {
    dir: PathBuf,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoredPhoto {
    pub sha256: String,
    pub bytes: usize,
}

impl PhotoStore {
    pub fn open(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir)?;
        Ok(PhotoStore {
            dir: dir.to_path_buf(),
        })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path_for(&self, sha256: &str) -> PathBuf {
        self.dir.join(format!("{sha256}.jpg"))
    }

    pub fn thumb_path_for(&self, sha256: &str) -> PathBuf {
        self.dir.join(format!("{sha256}.thumb.jpg"))
    }

    /// Screen copy used by the hero and other large pictures.
    pub fn screen_path_for(&self, sha256: &str) -> PathBuf {
        self.dir.join(format!("{sha256}.screen.jpg"))
    }

    pub fn has(&self, sha256: &str) -> bool {
        self.path_for(sha256).is_file()
    }

    /// Store a JPEG under the SHA-256 of the original bytes. The file on disk
    /// is those bytes, untouched. A screen copy (long side 2560, JPEG quality
    /// 90) is written beside it when the original is larger than that. A 320
    /// px thumbnail is the only smaller copy.
    ///
    /// The previous store replaced anything over 2560 px with a Triangle
    /// resize at JPEG quality 80, and named the file by the hash of that
    /// smaller file. The screen then showed the 320 px thumbnail.
    pub fn save_jpeg(&self, bytes: &[u8]) -> Result<StoredPhoto> {
        self.save_jpeg_max_edge(bytes, 2560)
    }

    pub fn save_jpeg_max_edge(&self, bytes: &[u8], max_edge: u32) -> Result<StoredPhoto> {
        if !looks_like_jpeg(bytes) {
            return Err(Error::new("photo is not a jpeg"));
        }
        let decoded = image::load_from_memory(bytes)?;
        let sha256 = sha256_hex(bytes);
        let path = self.path_for(&sha256);
        if !path.exists() {
            write_atomic(&path, bytes)?;
        }
        let screen_path = self.screen_path_for(&sha256);
        let thumb_path = self.thumb_path_for(&sha256);
        let long_edge = decoded.width().max(decoded.height());
        if max_edge > 0 && long_edge > max_edge {
            let scaled = decoded.resize(max_edge, max_edge, FilterType::Lanczos3);
            if !screen_path.exists() {
                write_atomic(&screen_path, &encode_jpeg(&scaled.to_rgb8(), 90)?)?;
            }
            if !thumb_path.exists() {
                let thumb = scaled.thumbnail(320, 320).to_rgb8();
                write_atomic(&thumb_path, &encode_jpeg(&thumb, 70)?)?;
            }
        } else {
            if !screen_path.exists() {
                // Already small enough. The screen copy is the original file,
                // not a second compression.
                write_atomic(&screen_path, bytes)?;
            }
            if !thumb_path.exists() {
                let thumb = decoded.thumbnail(320, 320).to_rgb8();
                write_atomic(&thumb_path, &encode_jpeg(&thumb, 70)?)?;
            }
        }
        Ok(StoredPhoto {
            sha256,
            bytes: bytes.len(),
        })
    }

    pub fn read(&self, sha256: &str) -> Result<Vec<u8>> {
        let path = self.path_for(sha256);
        let bytes =
            std::fs::read(&path).map_err(|_| Error::new(format!("missing photo {sha256}")))?;
        let got = sha256_hex(&bytes);
        if got != sha256 {
            return Err(Error::new(format!(
                "photo {sha256} on disk hashes to {got}"
            )));
        }
        Ok(bytes)
    }

    pub fn read_thumb(&self, sha256: &str) -> Result<Vec<u8>> {
        let path = self.thumb_path_for(sha256);
        if path.is_file() {
            return Ok(std::fs::read(path)?);
        }
        self.read(sha256)
    }

    /// Bytes of photo files on this device, including the small copies.
    pub fn stored_bytes(&self) -> Result<u64> {
        let mut total = 0u64;
        for entry in std::fs::read_dir(&self.dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                total += entry.metadata()?.len();
            }
        }
        Ok(total)
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn looks_like_jpeg(bytes: &[u8]) -> bool {
    bytes.len() > 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF
}

/// Date and GPS read from a JPEG's EXIF segment, when the camera wrote them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JpegMeta {
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    /// Year, month, day, hour, minute, second, as the camera wrote them.
    pub taken: Option<(i32, u32, u32, u32, u32, u32)>,
}

pub fn jpeg_meta(bytes: &[u8]) -> JpegMeta {
    let mut meta = JpegMeta::default();
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return meta;
    }
    let mut i = 2usize;
    while i + 4 < bytes.len() {
        if bytes[i] != 0xFF {
            break;
        }
        let marker = bytes[i + 1];
        // Start of scan, or end of image: the rest is not a header.
        if marker == 0xDA || marker == 0xD9 {
            break;
        }
        if marker == 0x00 || marker == 0xFF {
            i += 1;
            continue;
        }
        // Standalone markers have no length.
        if matches!(marker, 0xD0..=0xD7 | 0x01) {
            i += 2;
            continue;
        }
        let len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if len < 2 || i + 2 + len > bytes.len() {
            break;
        }
        let segment = &bytes[i + 4..i + 2 + len];
        if marker == 0xE1 && segment.starts_with(b"Exif\0\0") && segment.len() > 6 {
            parse_tiff(&segment[6..], &mut meta);
        }
        i += 2 + len;
    }
    meta
}

fn parse_tiff(tiff: &[u8], meta: &mut JpegMeta) {
    if tiff.len() < 8 {
        return;
    }
    let be = tiff.starts_with(b"MM");
    let le = tiff.starts_with(b"II");
    if !be && !le || u16_at(tiff, 2, be) != 42 {
        return;
    }
    let ifd0 = u32_at(tiff, 4, be) as usize;
    let entries = read_ifd(tiff, ifd0, be);
    let mut gps_at = None;
    let mut exif_at = None;
    for entry in &entries {
        match entry.tag {
            0x8825 => gps_at = Some(entry.inline_u32(be) as usize),
            0x8769 => exif_at = Some(entry.inline_u32(be) as usize),
            0x0132 => {
                if meta.taken.is_none() {
                    if let Some(text) = entry.ascii(tiff, be) {
                        meta.taken = parse_exif_datetime(&text);
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(off) = exif_at {
        for entry in read_ifd(tiff, off, be) {
            if entry.tag == 0x9003 || entry.tag == 0x9004 {
                if let Some(text) = entry.ascii(tiff, be) {
                    if let Some(taken) = parse_exif_datetime(&text) {
                        meta.taken = Some(taken);
                    }
                }
            }
        }
    }
    if let Some(off) = gps_at {
        let mut lat = None;
        let mut lat_ref = None;
        let mut lon = None;
        let mut lon_ref = None;
        for entry in read_ifd(tiff, off, be) {
            match entry.tag {
                1 => lat_ref = entry.ascii(tiff, be),
                2 => lat = entry.dms(tiff, be),
                3 => lon_ref = entry.ascii(tiff, be),
                4 => lon = entry.dms(tiff, be),
                _ => {}
            }
        }
        if let (Some(value), Some(reference)) = (lat, lat_ref) {
            let sign = if reference.starts_with('S') {
                -1.0
            } else {
                1.0
            };
            meta.lat = Some(sign * value);
        }
        if let (Some(value), Some(reference)) = (lon, lon_ref) {
            let sign = if reference.starts_with('W') {
                -1.0
            } else {
                1.0
            };
            meta.lon = Some(sign * value);
        }
    }
}

struct IfdEntry {
    tag: u16,
    typ: u16,
    count: u32,
    raw: [u8; 4],
}

impl IfdEntry {
    fn inline_u32(&self, be: bool) -> u32 {
        if be {
            u32::from_be_bytes(self.raw)
        } else {
            u32::from_le_bytes(self.raw)
        }
    }

    fn unit_size(&self) -> usize {
        match self.typ {
            1 | 2 => 1,
            3 => 2,
            4 => 4,
            5 | 10 => 8,
            _ => 1,
        }
    }

    fn bytes(&self, tiff: &[u8], be: bool) -> Option<Vec<u8>> {
        let size = self.unit_size().saturating_mul(self.count as usize);
        if size == 0 {
            return None;
        }
        if size <= 4 {
            return Some(self.raw[..size.min(4)].to_vec());
        }
        let off = self.inline_u32(be) as usize;
        tiff.get(off..off.saturating_add(size)).map(|s| s.to_vec())
    }

    fn ascii(&self, tiff: &[u8], be: bool) -> Option<String> {
        if self.typ != 2 {
            return None;
        }
        let bytes = self.bytes(tiff, be)?;
        let text = std::str::from_utf8(&bytes).ok()?;
        Some(text.trim_end_matches('\0').trim().to_string())
    }

    fn dms(&self, tiff: &[u8], be: bool) -> Option<f64> {
        if self.typ != 5 || self.count < 3 {
            return None;
        }
        let bytes = self.bytes(tiff, be)?;
        if bytes.len() < 24 {
            return None;
        }
        let mut parts = [0.0f64; 3];
        for i in 0..3 {
            let o = i * 8;
            let n = u32_at(&bytes, o, be) as f64;
            let d = u32_at(&bytes, o + 4, be) as f64;
            parts[i] = if d == 0.0 { 0.0 } else { n / d };
        }
        Some(parts[0] + parts[1] / 60.0 + parts[2] / 3600.0)
    }
}

fn read_ifd(tiff: &[u8], offset: usize, be: bool) -> Vec<IfdEntry> {
    if offset + 2 > tiff.len() {
        return Vec::new();
    }
    let count = u16_at(tiff, offset, be) as usize;
    let mut out = Vec::with_capacity(count.min(64));
    for i in 0..count.min(64) {
        let at = offset + 2 + i * 12;
        if at + 12 > tiff.len() {
            break;
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&tiff[at + 8..at + 12]);
        out.push(IfdEntry {
            tag: u16_at(tiff, at, be),
            typ: u16_at(tiff, at + 2, be),
            count: u32_at(tiff, at + 4, be),
            raw,
        });
    }
    out
}

fn u16_at(bytes: &[u8], offset: usize, be: bool) -> u16 {
    let Some(chunk) = bytes.get(offset..offset + 2) else {
        return 0;
    };
    if be {
        u16::from_be_bytes([chunk[0], chunk[1]])
    } else {
        u16::from_le_bytes([chunk[0], chunk[1]])
    }
}

fn u32_at(bytes: &[u8], offset: usize, be: bool) -> u32 {
    let Some(chunk) = bytes.get(offset..offset + 4) else {
        return 0;
    };
    if be {
        u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
    } else {
        u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
    }
}

fn parse_exif_datetime(text: &str) -> Option<(i32, u32, u32, u32, u32, u32)> {
    // "YYYY:MM:DD HH:MM:SS"
    let bytes = text.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let y = text.get(0..4)?.parse().ok()?;
    let m = text.get(5..7)?.parse().ok()?;
    let d = text.get(8..10)?.parse().ok()?;
    let hh = text.get(11..13)?.parse().ok()?;
    let mm = text.get(14..16)?.parse().ok()?;
    let ss = text.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || hh > 23 || mm > 59 || ss > 60 {
        return None;
    }
    Some((y, m, d, hh, mm, ss))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn encode_jpeg(img: &RgbImage, quality: u8) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality).write_image(
        img.as_raw(),
        img.width(),
        img.height(),
        ExtendedColorType::Rgb8,
    )?;
    Ok(out)
}

/// A small solid-color JPEG. Tests use it so we never need a fixture photo.
pub fn solid_jpeg(width: u32, height: u32, rgb: [u8; 3]) -> Result<Vec<u8>> {
    marked_jpeg(width, height, rgb, 0)
}

/// Solid JPEG with a few pixels set from `mark`, so each mark is a new file
/// and therefore a new content hash.
pub fn marked_jpeg(width: u32, height: u32, rgb: [u8; 3], mark: u32) -> Result<Vec<u8>> {
    let mut img = RgbImage::new(width.max(4), height.max(1));
    for px in img.pixels_mut() {
        *px = image::Rgb(rgb);
    }
    let bytes = mark.to_le_bytes();
    for (i, byte) in bytes.iter().enumerate() {
        img.put_pixel(i as u32, 0, image::Rgb([*byte, rgb[1], rgb[2]]));
    }
    encode_jpeg(&img, 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_name_is_stable_and_deduped() {
        let dir = tempfile::tempdir().unwrap();
        let store = PhotoStore::open(dir.path()).unwrap();
        let jpeg = solid_jpeg(8, 8, [20, 80, 40]).unwrap();
        let first = store.save_jpeg(&jpeg).unwrap();
        let second = store.save_jpeg(&jpeg).unwrap();
        assert_eq!(first.sha256, second.sha256);
        assert_eq!(first.sha256, sha256_hex(&jpeg));
        assert_eq!(store.read(&first.sha256).unwrap(), jpeg);
        let jpg_count = std::fs::read_dir(dir.path())
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .ok()
                    .and_then(|e| e.path().extension().map(|x| x == "jpg"))
                    .unwrap_or(false)
            })
            .count();
        // Original, screen copy, and thumbnail.
        assert_eq!(jpg_count, 3);
        assert!(store.thumb_path_for(&first.sha256).is_file());
        assert_eq!(
            std::fs::read(store.screen_path_for(&first.sha256)).unwrap(),
            jpeg
        );
    }

    #[test]
    fn large_photo_keeps_the_original_and_a_screen_copy() {
        let dir = tempfile::tempdir().unwrap();
        let store = PhotoStore::open(dir.path()).unwrap();
        let jpeg = solid_jpeg(3000, 1200, [40, 90, 60]).unwrap();
        let stored = store.save_jpeg(&jpeg).unwrap();
        assert_eq!(store.read(&stored.sha256).unwrap(), jpeg);
        let screen_bytes = std::fs::read(store.screen_path_for(&stored.sha256)).unwrap();
        assert_ne!(screen_bytes, jpeg);
        let screen = image::load_from_memory(&screen_bytes).unwrap();
        assert_eq!(screen.width().max(screen.height()), 2560);
        assert!(screen.width() >= 2000, "width {}", screen.width());
        let thumb = image::load_from_memory(&store.read_thumb(&stored.sha256).unwrap()).unwrap();
        assert!(thumb.width() <= 320 && thumb.height() <= 320);
    }

    #[test]
    fn reads_gps_and_time_from_exif() {
        let jpeg = solid_jpeg(8, 8, [10, 20, 30]).unwrap();
        let with = insert_exif(&jpeg);
        let meta = jpeg_meta(&with);
        let (lat, lon) = (meta.lat.unwrap(), meta.lon.unwrap());
        assert!((lat - 39.5).abs() < 0.0001, "{lat}");
        assert!((lon + 105.25).abs() < 0.0001, "{lon}");
        assert_eq!(meta.taken, Some((2026, 11, 21, 15, 4, 0)));
        assert!(jpeg_meta(&jpeg).lat.is_none());
    }

    /// Little-endian EXIF: GPS 39°30'0" N, 105°15'0" W, and a taken time.
    fn insert_exif(jpeg: &[u8]) -> Vec<u8> {
        fn push_u16(buf: &mut Vec<u8>, v: u16) {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        fn push_u32(buf: &mut Vec<u8>, v: u32) {
            buf.extend_from_slice(&v.to_le_bytes());
        }
        fn entry(buf: &mut Vec<u8>, tag: u16, typ: u16, count: u32, value: u32) {
            push_u16(buf, tag);
            push_u16(buf, typ);
            push_u32(buf, count);
            push_u32(buf, value);
        }
        // Layout: header 8, IFD0 (2 + 2*12 + 4), Exif IFD, GPS IFD, then payloads.
        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II");
        push_u16(&mut tiff, 42);
        push_u32(&mut tiff, 8);
        push_u16(&mut tiff, 2);
        let exif_ifd = 8 + 2 + 2 * 12 + 4;
        let gps_ifd = exif_ifd + 2 + 12 + 4;
        entry(&mut tiff, 0x8769, 4, 1, exif_ifd as u32);
        entry(&mut tiff, 0x8825, 4, 1, gps_ifd as u32);
        push_u32(&mut tiff, 0);
        // Exif IFD: DateTimeOriginal, stored just after the GPS IFD.
        let dt_off = gps_ifd + 2 + 4 * 12 + 4;
        push_u16(&mut tiff, 1);
        entry(&mut tiff, 0x9003, 2, 20, dt_off as u32);
        push_u32(&mut tiff, 0);
        // GPS IFD.
        let lat_off = dt_off + 20;
        let lon_off = lat_off + 24;
        push_u16(&mut tiff, 4);
        entry(&mut tiff, 1, 2, 2, u32::from_le_bytes(*b"N\0\0\0"));
        entry(&mut tiff, 2, 5, 3, lat_off as u32);
        entry(&mut tiff, 3, 2, 2, u32::from_le_bytes(*b"W\0\0\0"));
        entry(&mut tiff, 4, 5, 3, lon_off as u32);
        push_u32(&mut tiff, 0);
        tiff.extend_from_slice(b"2026:11:21 15:04:00\0");
        for (n, d) in [(39u32, 1u32), (30, 1), (0, 1)] {
            push_u32(&mut tiff, n);
            push_u32(&mut tiff, d);
        }
        for (n, d) in [(105u32, 1u32), (15, 1), (0, 1)] {
            push_u32(&mut tiff, n);
            push_u32(&mut tiff, d);
        }
        let mut app = b"Exif\0\0".to_vec();
        app.extend_from_slice(&tiff);
        let len = (app.len() + 2) as u16;
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&app);
        out.extend_from_slice(&jpeg[2..]);
        out
    }

    #[test]
    fn rejects_non_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let store = PhotoStore::open(dir.path()).unwrap();
        let err = store.save_jpeg(b"not a photo").unwrap_err();
        assert!(err.to_string().contains("jpeg"));
    }
}
