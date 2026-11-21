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

    pub fn has(&self, sha256: &str) -> bool {
        self.path_for(sha256).is_file()
    }

    /// Store a JPEG under its SHA-256. The same bytes always land on the same
    /// name, so two devices never overwrite each other's photos.
    ///
    /// Phone cameras hand us 12 megapixel files. Those are shrunk so the long
    /// edge is at most 2560 pixels before they are stored. The hash is of the
    /// bytes we keep. Smaller files are stored unchanged.
    pub fn save_jpeg(&self, bytes: &[u8]) -> Result<StoredPhoto> {
        self.save_jpeg_max_edge(bytes, 2560)
    }

    pub fn save_jpeg_max_edge(&self, bytes: &[u8], max_edge: u32) -> Result<StoredPhoto> {
        if !looks_like_jpeg(bytes) {
            return Err(Error::new("photo is not a jpeg"));
        }
        let decoded = image::load_from_memory(bytes)?;
        let long_edge = decoded.width().max(decoded.height());
        let stored = if max_edge > 0 && long_edge > max_edge {
            let scaled = decoded.resize(max_edge, max_edge, FilterType::Triangle);
            let encoded = encode_jpeg(&scaled.to_rgb8(), 80)?;
            let sha256 = sha256_hex(&encoded);
            self.write_original_and_thumb(&sha256, &encoded, &scaled)?;
            return Ok(StoredPhoto {
                sha256,
                bytes: encoded.len(),
            });
        } else {
            bytes.to_vec()
        };
        let sha256 = sha256_hex(&stored);
        self.write_original_and_thumb(&sha256, &stored, &decoded)?;
        Ok(StoredPhoto {
            sha256,
            bytes: stored.len(),
        })
    }

    fn write_original_and_thumb(
        &self,
        sha256: &str,
        original: &[u8],
        image: &image::DynamicImage,
    ) -> Result<()> {
        let path = self.path_for(sha256);
        if !path.exists() {
            write_atomic(&path, original)?;
        }
        let thumb_path = self.thumb_path_for(sha256);
        if !thumb_path.exists() {
            let thumb = image.thumbnail(320, 320).to_rgb8();
            write_atomic(&thumb_path, &encode_jpeg(&thumb, 70)?)?;
        }
        Ok(())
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
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn looks_like_jpeg(bytes: &[u8]) -> bool {
    bytes.len() > 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF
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
        // Original plus thumbnail.
        assert_eq!(jpg_count, 2);
        assert!(store.thumb_path_for(&first.sha256).is_file());
    }

    #[test]
    fn large_photo_is_shrunk_before_it_is_stored() {
        let dir = tempfile::tempdir().unwrap();
        let store = PhotoStore::open(dir.path()).unwrap();
        let jpeg = solid_jpeg(3000, 1200, [40, 90, 60]).unwrap();
        let stored = store.save_jpeg(&jpeg).unwrap();
        let kept = store.read(&stored.sha256).unwrap();
        let decoded = image::load_from_memory(&kept).unwrap();
        assert!(decoded.width().max(decoded.height()) <= 2560);
        assert!(decoded.width() >= 2000, "width {}", decoded.width());
        assert!(store.thumb_path_for(&stored.sha256).is_file());
        let thumb = image::load_from_memory(&store.read_thumb(&stored.sha256).unwrap()).unwrap();
        assert!(thumb.width() <= 320 && thumb.height() <= 320);
    }

    #[test]
    fn rejects_non_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let store = PhotoStore::open(dir.path()).unwrap();
        let err = store.save_jpeg(b"not a photo").unwrap_err();
        assert!(err.to_string().contains("jpeg"));
    }
}
