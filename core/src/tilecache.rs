//! Folder of map tiles next to the rest of the app data (`map-tiles/`
//! inside the data directory). A tile that has been shown is a file.
//! The next open reads that file and does not ask the network.
//!
//! Pictures come from USGS The National Map topo service, which is public
//! domain and needs no key. The viewer asks in XYZ order. The service uses
//! the same order: `{z}/{y}/{x}`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

use crate::error::{Error, Result};

const USGS_TOPO_TILE: &str =
    "https://basemap.nationalmap.gov/arcgis/rest/services/USGSTopo/MapServer/tile";
const USGS_USER_AGENT: &str = "Reclamation (personal land project map; USGS public-domain tiles)";
const MAX_TILE_BYTES: u64 = 2_000_000;

/// Why a tile could not be drawn. This is not a failure of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TileGap {
    /// The computer is offline, or the map service did not answer.
    /// Nothing was saved.
    Offline,
    /// The service has no picture for this square.
    Unavailable,
}

pub(crate) struct TileBytes {
    pub bytes: Vec<u8>,
    pub mime: &'static str,
}

pub(crate) enum TileLook {
    Image(TileBytes),
    Gap(TileGap),
}

pub(crate) trait TileFetch: Send {
    fn fetch(&self, z: u32, x: u32, y: u32) -> std::result::Result<Vec<u8>, TileGap>;
}

pub(crate) struct UsgsTopo;

impl TileFetch for UsgsTopo {
    fn fetch(&self, z: u32, x: u32, y: u32) -> std::result::Result<Vec<u8>, TileGap> {
        fetch_usgs(z, x, y)
    }
}

pub(crate) struct TileCache {
    dir: PathBuf,
    fetch: Box<dyn TileFetch>,
}

impl TileCache {
    pub(crate) fn open(dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&dir)?;
        Ok(TileCache {
            dir,
            fetch: Box::new(UsgsTopo),
        })
    }

    #[cfg(test)]
    pub(crate) fn set_fetch(&mut self, fetch: Box<dyn TileFetch>) {
        self.fetch = fetch;
    }

    #[cfg(test)]
    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// File already saved for this square, if it is a real image.
    pub(crate) fn read(&self, z: u32, x: u32, y: u32) -> Result<Option<TileBytes>> {
        if !tile_in_world(z, x, y) {
            return Ok(None);
        }
        for ext in ["jpg", "png"] {
            let path = tile_file(&self.dir, z, x, y, ext);
            if !path.is_file() {
                continue;
            }
            let bytes = std::fs::read(&path)?;
            if let Some(mime) = image_mime(&bytes) {
                return Ok(Some(TileBytes { bytes, mime }));
            }
        }
        Ok(None)
    }

    pub(crate) fn store(&self, z: u32, x: u32, y: u32, bytes: &[u8]) -> Result<()> {
        let ext = match image_mime(bytes) {
            Some("image/png") => "png",
            Some(_) => "jpg",
            None => return Err(Error::new("tile is not an image")),
        };
        if !tile_in_world(z, x, y) {
            return Err(Error::new("tile is outside the map"));
        }
        let path = tile_file(&self.dir, z, x, y, ext);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{ext}.part"));
        std::fs::write(&tmp, bytes)?;
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Download one tile and save it. A saved file is what the next open reads.
    pub(crate) fn download(&self, z: u32, x: u32, y: u32) -> Result<TileLook> {
        if !tile_in_world(z, x, y) {
            return Ok(TileLook::Gap(TileGap::Unavailable));
        }
        match self.fetch.fetch(z, x, y) {
            Ok(bytes) => match image_mime(&bytes) {
                Some(mime) => {
                    let _ = self.store(z, x, y, &bytes);
                    Ok(TileLook::Image(TileBytes { bytes, mime }))
                }
                None => Ok(TileLook::Gap(TileGap::Unavailable)),
            },
            Err(gap) => Ok(TileLook::Gap(gap)),
        }
    }
}

pub(crate) fn image_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.len() >= 8
        && bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A])
    {
        Some("image/png")
    } else {
        None
    }
}

fn tile_in_world(z: u32, x: u32, y: u32) -> bool {
    if z > 19 {
        return false;
    }
    let max = 1u32 << z;
    x < max && y < max
}

fn tile_file(dir: &Path, z: u32, x: u32, y: u32, ext: &str) -> PathBuf {
    dir.join(z.to_string())
        .join(x.to_string())
        .join(format!("{y}.{ext}"))
}

fn fetch_usgs(z: u32, x: u32, y: u32) -> std::result::Result<Vec<u8>, TileGap> {
    let url = format!("{USGS_TOPO_TILE}/{z}/{y}/{x}");
    let response = agent().get(&url).set("User-Agent", USGS_USER_AGENT).call();
    let resp = match response {
        Ok(resp) => resp,
        Err(ureq::Error::Status(code, _)) => {
            return Err(gap_for_status(code));
        }
        Err(ureq::Error::Transport(_)) => return Err(TileGap::Offline),
    };
    let mut bytes = Vec::new();
    let mut reader = resp.into_reader().take(MAX_TILE_BYTES);
    if reader.read_to_end(&mut bytes).is_err() {
        return Err(TileGap::Offline);
    }
    if bytes.len() as u64 >= MAX_TILE_BYTES {
        return Err(TileGap::Unavailable);
    }
    Ok(bytes)
}

fn gap_for_status(code: u16) -> TileGap {
    if code == 408 || code == 429 || code >= 500 {
        TileGap::Offline
    } else {
        TileGap::Unavailable
    }
}

fn agent() -> &'static ureq::Agent {
    static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
        ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(8))
            .build()
    });
    &AGENT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::photos::solid_jpeg;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    struct SharedScript {
        calls: Arc<AtomicUsize>,
        body: std::result::Result<Vec<u8>, TileGap>,
    }

    impl TileFetch for SharedScript {
        fn fetch(&self, _z: u32, _x: u32, _y: u32) -> std::result::Result<Vec<u8>, TileGap> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.body.clone()
        }
    }

    fn open_script(
        body: std::result::Result<Vec<u8>, TileGap>,
    ) -> (tempfile::TempDir, TileCache, Arc<AtomicUsize>) {
        let dir = tempfile::tempdir().unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let cache = TileCache {
            dir: dir.path().join("map-tiles"),
            fetch: Box::new(SharedScript {
                calls: calls.clone(),
                body,
            }),
        };
        (dir, cache, calls)
    }

    #[test]
    fn second_view_reads_the_file_and_does_not_fetch() {
        let jpeg = solid_jpeg(8, 8, [40, 90, 140]).unwrap();
        let (_dir, cache, calls) = open_script(Ok(jpeg.clone()));
        match cache.download(13, 1592, 3121).unwrap() {
            TileLook::Image(img) => assert_eq!(img.bytes, jpeg),
            TileLook::Gap(gap) => panic!("gap {gap:?}"),
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let saved = cache.dir().join("13/1592/3121.jpg");
        assert!(saved.is_file(), "missing {}", saved.display());
        match cache.read(13, 1592, 3121).unwrap() {
            Some(img) => assert_eq!(img.bytes, jpeg),
            None => panic!("cache miss"),
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1, "read must not fetch");
    }

    #[test]
    fn cached_file_wins_over_a_later_download() {
        let first = solid_jpeg(8, 8, [10, 20, 30]).unwrap();
        let second = solid_jpeg(8, 8, [200, 10, 10]).unwrap();
        let (_dir, cache, calls) = open_script(Ok(second));
        cache.store(12, 4, 5, &first).unwrap();
        let hit = cache.read(12, 4, 5).unwrap().expect("cached");
        assert_eq!(hit.bytes, first);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn offline_miss_saves_nothing() {
        let (dir, cache, calls) = open_script(Err(TileGap::Offline));
        match cache.download(13, 1, 2).unwrap() {
            TileLook::Gap(TileGap::Offline) => {}
            TileLook::Gap(TileGap::Unavailable) => panic!("unavailable"),
            TileLook::Image(_) => panic!("saved an offline miss"),
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(!dir.path().join("map-tiles/13/1/2.jpg").exists());
    }

    #[test]
    fn a_page_that_is_not_an_image_is_not_saved() {
        let (_dir, cache, _) = open_script(Ok(b"<html>no</html>".to_vec()));
        match cache.download(13, 3, 4).unwrap() {
            TileLook::Gap(TileGap::Unavailable) => {}
            TileLook::Gap(TileGap::Offline) => panic!("offline"),
            TileLook::Image(_) => panic!("stored a non-image"),
        }
        assert!(cache.read(13, 3, 4).unwrap().is_none());
    }

    #[test]
    fn a_tile_outside_the_world_is_not_fetched() {
        let (_dir, cache, calls) = open_script(Ok(solid_jpeg(8, 8, [1, 2, 3]).unwrap()));
        match cache.download(30, 0, 0).unwrap() {
            TileLook::Gap(TileGap::Unavailable) => {}
            TileLook::Gap(TileGap::Offline) => panic!("offline"),
            TileLook::Image(_) => panic!("fetched an impossible tile"),
        }
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    #[ignore = "talks to the USGS topo service"]
    fn usgs_topo_tile_is_saved_and_reread_without_another_fetch() {
        let dir = tempfile::tempdir().unwrap();
        let mut cache = TileCache::open(dir.path().join("map-tiles")).unwrap();
        let look = cache.download(12, 796, 1560).unwrap();
        let bytes = match look {
            TileLook::Image(img) => {
                assert_eq!(img.mime, "image/jpeg");
                assert!(img.bytes.len() > 8_000, "bytes {}", img.bytes.len());
                img.bytes
            }
            TileLook::Gap(gap) => panic!("usgs gap {gap:?}"),
        };
        let saved = cache.dir().join("12/796/1560.jpg");
        assert_eq!(std::fs::read(&saved).unwrap(), bytes);
        cache.set_fetch(Box::new(SharedScript {
            calls: Arc::new(AtomicUsize::new(0)),
            body: Err(TileGap::Offline),
        }));
        let again = cache.read(12, 796, 1560).unwrap().expect("reread");
        assert_eq!(again.bytes, bytes);
    }
}
