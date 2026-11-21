use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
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
    pub fn save_jpeg(&self, bytes: &[u8]) -> Result<StoredPhoto> {
        if !looks_like_jpeg(bytes) {
            return Err(Error::new("photo is not a jpeg"));
        }
        // Decode once so a truncated or disguised file is rejected, and so we
        // can write a small thumbnail for the timeline.
        let decoded = image::load_from_memory(bytes)?;
        let sha256 = sha256_hex(bytes);
        let path = self.path_for(&sha256);
        if !path.exists() {
            write_atomic(&path, bytes)?;
        }
        let thumb_path = self.thumb_path_for(&sha256);
        if !thumb_path.exists() {
            let thumb = decoded.thumbnail(320, 320);
            let rgb = thumb.to_rgb8();
            let encoded = encode_jpeg(&rgb, 70)?;
            write_atomic(&thumb_path, &encoded)?;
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
    fn rejects_non_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let store = PhotoStore::open(dir.path()).unwrap();
        let err = store.save_jpeg(b"not a photo").unwrap_err();
        assert!(err.to_string().contains("jpeg"));
    }
}
