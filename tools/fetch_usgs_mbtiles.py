#!/usr/bin/env python3
"""Rebuild fixtures/usgs-topo-sample.mbtiles from USGS topo tiles.

The National Map tiles are public domain. The app never calls this URL;
the spike commits the small MBTiles file and reads it offline.
"""

from __future__ import annotations

import math
import sqlite3
import urllib.request
from pathlib import Path

PIN_LAT, PIN_LON = 39.32, -110.02
OUT = Path(__file__).resolve().parents[1] / "fixtures" / "usgs-topo-sample.mbtiles"
TILE = "https://basemap.nationalmap.gov/arcgis/rest/services/USGSTopo/MapServer/tile/{z}/{y}/{x}"


def xyz(lat: float, lon: float, zoom: int) -> tuple[int, int]:
    n = 2**zoom
    x = int((lon + 180.0) / 360.0 * n)
    lat_rad = math.radians(lat)
    y = int((1.0 - math.log(math.tan(lat_rad) + 1 / math.cos(lat_rad)) / math.pi) / 2.0 * n)
    return x, y


def main() -> None:
    opener = urllib.request.build_opener()
    opener.addheaders = [("User-Agent", "reclamation-spike/0.1 (offline public-domain USGS topo fixture)")]
    tiles: list[tuple[int, int, int, bytes]] = []
    for zoom, radius in ((11, 1), (12, 1), (13, 1)):
        cx, cy = xyz(PIN_LAT, PIN_LON, zoom)
        for dx in range(-radius, radius + 1):
            for dy in range(-radius, radius + 1):
                x, y = cx + dx, cy + dy
                data = opener.open(TILE.format(z=zoom, y=y, x=x), timeout=30).read()
                if not data.startswith(b"\xff\xd8"):
                    raise SystemExit(f"not a jpeg: z={zoom} x={x} y={y}")
                tiles.append((zoom, x, y, data))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    if OUT.exists():
        OUT.unlink()
    conn = sqlite3.connect(OUT)
    conn.execute("CREATE TABLE metadata (name TEXT PRIMARY KEY, value TEXT)")
    conn.execute(
        """CREATE TABLE tiles (
            zoom_level INTEGER, tile_column INTEGER, tile_row INTEGER, tile_data BLOB,
            PRIMARY KEY (zoom_level, tile_column, tile_row))"""
    )
    meta = {
        "name": "USGS Topo sample",
        "format": "jpg",
        "type": "baselayer",
        "scheme": "tms",
        "attribution": "USGS The National Map, public domain",
        "minzoom": "11",
        "maxzoom": "13",
        "center": f"{PIN_LON},{PIN_LAT},12",
        "bounds": "-110.20,39.20,-109.85,39.45",
    }
    for key, value in meta.items():
        conn.execute("INSERT INTO metadata (name, value) VALUES (?, ?)", (key, value))
    for zoom, x, y, data in tiles:
        y_tms = (1 << zoom) - 1 - y
        conn.execute(
            "INSERT INTO tiles (zoom_level, tile_column, tile_row, tile_data) VALUES (?, ?, ?, ?)",
            (zoom, x, y_tms, data),
        )
    conn.commit()
    print(f"wrote {OUT} tiles={len(tiles)} bytes={OUT.stat().st_size}")


if __name__ == "__main__":
    main()
