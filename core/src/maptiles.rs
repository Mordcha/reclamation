use std::path::Path;

use rusqlite::{params, Connection};

use crate::error::{Error, Result};

/// Read-only MBTiles reader. Tiles are stored in the MBTiles TMS row scheme
/// (the spec flips Y relative to XYZ). The viewer asks in XYZ; we flip here.
///
/// There is no network code in this module. If the file does not contain a
/// tile, the viewer draws an empty cell.
pub struct MapTiles {
    conn: Connection,
}

impl MapTiles {
    pub fn open(path: &Path) -> Result<Self> {
        if !path.is_file() {
            return Err(Error::new(format!("mbtiles not found: {}", path.display())));
        }
        let conn = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        Ok(MapTiles { conn })
    }

    pub fn metadata(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM metadata WHERE name = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn get_xyz(&self, z: u32, x: u32, y: u32) -> Result<Option<Vec<u8>>> {
        if z > 28 {
            return Ok(None);
        }
        let max = 1u32 << z;
        if x >= max || y >= max {
            return Ok(None);
        }
        let y_tms = max - 1 - y;
        let mut stmt = self.conn.prepare(
            "SELECT tile_data FROM tiles
             WHERE zoom_level = ?1 AND tile_column = ?2 AND tile_row = ?3",
        )?;
        let mut rows = stmt.query(params![z, x, y_tms])?;
        if let Some(row) = rows.next()? {
            let bytes: Vec<u8> = row.get(0)?;
            Ok(Some(bytes))
        } else {
            Ok(None)
        }
    }
}

/// Web Mercator pixel position at the given zoom, origin top-left, 256px tiles.
pub fn latlon_to_world_px(lat: f64, lon: f64, zoom: u32) -> (f64, f64) {
    let lat = lat.clamp(-85.05112878, 85.05112878);
    let n = f64::from(1u32 << zoom);
    let x = (lon + 180.0) / 360.0 * n * 256.0;
    let lat_rad = lat.to_radians();
    let y = (1.0 - ((lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / std::f64::consts::PI)) / 2.0
        * n
        * 256.0;
    (x, y)
}

pub fn latlon_to_tile(lat: f64, lon: f64, zoom: u32) -> (u32, u32) {
    let (x, y) = latlon_to_world_px(lat, lon, zoom);
    let tx = (x / 256.0).floor() as u32;
    let ty = (y / 256.0).floor() as u32;
    let max = (1u32 << zoom) - 1;
    (tx.min(max), ty.min(max))
}

/// Write a one-zoom MBTiles file. `tiles` are XYZ coordinates.
pub fn write_mbtiles(
    path: &Path,
    zoom: u32,
    tiles: &[(u32, u32, Vec<u8>)],
    name: &str,
) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "
        CREATE TABLE metadata (name TEXT PRIMARY KEY, value TEXT);
        CREATE TABLE tiles (
            zoom_level INTEGER,
            tile_column INTEGER,
            tile_row INTEGER,
            tile_data BLOB,
            PRIMARY KEY (zoom_level, tile_column, tile_row)
        );
        ",
    )?;
    let format = if tiles
        .first()
        .map(|t| t.2.starts_with(&[0xFF, 0xD8]))
        .unwrap_or(false)
    {
        "jpg"
    } else {
        "png"
    };
    for (key, value) in [
        ("name", name),
        ("format", format),
        ("type", "baselayer"),
        ("scheme", "tms"),
        ("minzoom", &zoom.to_string()),
        ("maxzoom", &zoom.to_string()),
    ] {
        conn.execute(
            "INSERT INTO metadata (name, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
    }
    let max = 1u32 << zoom;
    for (x, y, data) in tiles {
        let y_tms = max - 1 - y;
        conn.execute(
            "INSERT INTO tiles (zoom_level, tile_column, tile_row, tile_data)
             VALUES (?1, ?2, ?3, ?4)",
            params![zoom, x, y_tms, data],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::photos::solid_jpeg;
    use std::path::PathBuf;

    #[test]
    fn usgs_sample_serves_the_pin_tile_with_no_network() {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../fixtures/usgs-topo-sample.mbtiles");
        let map = MapTiles::open(&path).expect("usgs sample mbtiles");
        let (x, y) = latlon_to_tile(39.32, -110.02, 12);
        assert_eq!((x, y), (796, 1560));
        let tile = map.get_xyz(12, x, y).unwrap().expect("pin tile");
        assert!(tile.starts_with(&[0xFF, 0xD8]), "tile is a jpeg");
        assert!(tile.len() > 8_000, "tile bytes {}", tile.len());
        assert_eq!(
            map.metadata("attribution").unwrap().as_deref(),
            Some("USGS The National Map, public domain")
        );
        assert!(map.get_xyz(12, 0, 0).unwrap().is_none());
    }

    #[test]
    fn tms_flip_roundtrip_and_equator_origin() {
        let (x, y) = latlon_to_world_px(0.0, 0.0, 0);
        assert!((x - 128.0).abs() < 0.01, "x={x}");
        assert!((y - 128.0).abs() < 0.01, "y={y}");

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("map.mbtiles");
        let jpeg = solid_jpeg(16, 16, [40, 90, 140]).unwrap();
        write_mbtiles(&path, 2, &[(1, 1, jpeg.clone())], "test").unwrap();
        let map = MapTiles::open(&path).unwrap();
        assert_eq!(map.metadata("scheme").unwrap().as_deref(), Some("tms"));
        assert_eq!(map.get_xyz(2, 1, 1).unwrap().unwrap(), jpeg);
        assert!(map.get_xyz(2, 0, 0).unwrap().is_none());
    }
}
