//! Turn a typed place into decimal degrees, or leave it as an address.
//!
//! Accepts a Google Maps copy such as `43°03'05.5"N 106°35'34.2"W`,
//! decimal degrees with a comma or a space, degrees and decimal minutes,
//! and the same forms with curly quotes or ′ ″. South and west are negative.

/// Latitude and longitude in decimal degrees, or nothing when `raw` is not
/// a coordinate pair (a street address, or numbers outside the map).
pub fn parse_coordinates(raw: &str) -> Option<(f64, f64)> {
    let text = normalize_marks(raw);
    let text = text.trim();
    if text.is_empty() || has_place_words(text) {
        return None;
    }
    let pair = if looks_marked(text) {
        parse_marked(text)?
    } else {
        parse_decimal_pair(text)?
    };
    if !(-90.0..=90.0).contains(&pair.0) || !(-180.0..=180.0).contains(&pair.1) {
        return None;
    }
    Some(pair)
}

fn normalize_marks(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        out.push(match c {
            '\u{2032}' | '\u{2018}' | '\u{2019}' | '\u{00b4}' | '\u{02b9}' | '\u{02bc}' => '\'',
            '\u{2033}' | '\u{201c}' | '\u{201d}' | '\u{02ba}' => '"',
            '\u{00ba}' | '\u{00b0}' => '°',
            '\u{00a0}' | '\u{202f}' => ' ',
            _ => c,
        });
    }
    out
}

fn has_place_words(text: &str) -> bool {
    let mut word = String::new();
    let mut extra = false;
    let flush = |word: &str, extra: &mut bool| {
        if word.is_empty() {
            return;
        }
        let upper = word.to_ascii_uppercase();
        if !matches!(
            upper.as_str(),
            "N" | "S" | "E" | "W" | "NORTH" | "SOUTH" | "EAST" | "WEST"
        ) {
            *extra = true;
        }
    };
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            word.push(c);
        } else {
            flush(&word, &mut extra);
            word.clear();
        }
    }
    flush(&word, &mut extra);
    extra
}

fn looks_marked(text: &str) -> bool {
    text.contains('°')
        || text.contains('\'')
        || text.contains('"')
        || text
            .chars()
            .any(|c| matches!(c.to_ascii_uppercase(), 'N' | 'S' | 'E' | 'W'))
}

fn parse_decimal_pair(text: &str) -> Option<(f64, f64)> {
    let parts: Vec<&str> = if text.contains(',') {
        text.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        text.split_whitespace().collect()
    };
    if parts.len() != 2 {
        return None;
    }
    let lat = parts[0].parse::<f64>().ok()?;
    let lon = parts[1].parse::<f64>().ok()?;
    if !lat.is_finite() || !lon.is_finite() {
        return None;
    }
    Some((lat, lon))
}

#[derive(Clone, Copy)]
struct Scan<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Scan<'a> {
    fn rest(&self) -> &'a str {
        &self.s[self.i..]
    }

    fn skip_sep(&mut self) {
        let mut n = 0;
        for c in self.rest().chars() {
            if c.is_whitespace() || c == ',' {
                n += c.len_utf8();
            } else {
                break;
            }
        }
        self.i += n;
    }

    fn number(&mut self) -> Option<f64> {
        self.skip_sep();
        let rest = self.rest();
        let bytes = rest.as_bytes();
        if bytes.is_empty() {
            return None;
        }
        let mut end = 0;
        if bytes[0] == b'+' || bytes[0] == b'-' {
            if bytes.len() == 1 {
                return None;
            }
            end = 1;
        }
        let mut saw_digit = false;
        let mut saw_dot = false;
        while end < bytes.len() {
            match bytes[end] {
                b'0'..=b'9' => {
                    saw_digit = true;
                    end += 1;
                }
                b'.' if !saw_dot => {
                    saw_dot = true;
                    end += 1;
                }
                _ => break,
            }
        }
        if !saw_digit {
            return None;
        }
        let n = rest[..end].parse::<f64>().ok()?;
        if !n.is_finite() {
            return None;
        }
        self.i += end;
        Some(n)
    }

    fn take_symbol(&mut self, symbol: char) -> bool {
        let mut n = 0;
        for c in self.rest().chars() {
            if c.is_whitespace() {
                n += c.len_utf8();
            } else {
                break;
            }
        }
        let after = &self.rest()[n..];
        if after.starts_with(symbol) {
            self.i += n + symbol.len_utf8();
            true
        } else {
            false
        }
    }

    fn hemisphere(&mut self) -> Option<char> {
        let saved = *self;
        self.skip_sep();
        let upper = self.rest().to_ascii_uppercase();
        for (word, hem) in [("NORTH", 'N'), ("SOUTH", 'S'), ("EAST", 'E'), ("WEST", 'W')] {
            if let Some(after) = upper.strip_prefix(word) {
                let letter = after
                    .chars()
                    .next()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false);
                if !letter {
                    self.i += word.len();
                    return Some(hem);
                }
            }
        }
        let mut chars = self.rest().chars();
        let c = match chars.next() {
            Some(c) => c,
            None => {
                *self = saved;
                return None;
            }
        };
        let u = c.to_ascii_uppercase();
        if matches!(u, 'N' | 'S' | 'E' | 'W') {
            let letter = chars
                .next()
                .map(|ch| ch.is_ascii_alphabetic())
                .unwrap_or(false);
            if !letter {
                self.i += c.len_utf8();
                return Some(u);
            }
        }
        *self = saved;
        None
    }
}

fn next_is_number(scan: &Scan<'_>) -> bool {
    let mut peek = *scan;
    peek.number().is_some()
}

fn to_decimal(
    deg: f64,
    minutes: Option<f64>,
    seconds: Option<f64>,
    hem: Option<char>,
) -> Option<f64> {
    if let Some(m) = minutes {
        if !(0.0..60.0).contains(&m) {
            return None;
        }
    }
    if let Some(s) = seconds {
        if !(0.0..60.0).contains(&s) {
            return None;
        }
    }
    let neg = deg < 0.0 || matches!(hem, Some('S') | Some('W'));
    let mut value = deg.abs();
    if let Some(m) = minutes {
        value += m / 60.0;
    }
    if let Some(s) = seconds {
        value += s / 3600.0;
    }
    if neg {
        value = -value;
    }
    if value.is_finite() {
        Some(value)
    } else {
        None
    }
}

fn parse_component(scan: &mut Scan<'_>) -> Option<(f64, Option<char>)> {
    let deg = scan.number()?;
    scan.take_symbol('°');
    let minutes = if next_is_number(scan) {
        Some(scan.number()?)
    } else {
        None
    };
    if minutes.is_some() {
        scan.take_symbol('\'');
    }
    let seconds = if next_is_number(scan) {
        Some(scan.number()?)
    } else {
        None
    };
    if seconds.is_some() {
        scan.take_symbol('"');
    }
    let hem = scan.hemisphere();
    let value = to_decimal(deg, minutes, seconds, hem)?;
    Some((value, hem))
}

fn parse_marked(text: &str) -> Option<(f64, f64)> {
    let mut scan = Scan { s: text, i: 0 };
    let first = parse_component(&mut scan)?;
    let second = parse_component(&mut scan)?;
    scan.skip_sep();
    if !scan.rest().is_empty() {
        return None;
    }
    arrange(first, second)
}

fn arrange(a: (f64, Option<char>), b: (f64, Option<char>)) -> Option<(f64, f64)> {
    let lat_hem = |h: Option<char>| matches!(h, Some('N') | Some('S'));
    let lon_hem = |h: Option<char>| matches!(h, Some('E') | Some('W'));
    let (lat, lon) = match (a.1, b.1) {
        (h1, h2) if lat_hem(h1) && lon_hem(h2) => (a.0, b.0),
        (h1, h2) if lon_hem(h1) && lat_hem(h2) => (b.0, a.0),
        (None, None) => (a.0, b.0),
        (h1, None) if lat_hem(h1) => (a.0, b.0),
        (None, h2) if lon_hem(h2) => (a.0, b.0),
        (h1, None) if lon_hem(h1) => (b.0, a.0),
        (None, h2) if lat_hem(h2) => (b.0, a.0),
        _ => return None,
    };
    Some((lat, lon))
}

#[cfg(test)]
mod tests {
    use super::parse_coordinates;

    fn near(got: (f64, f64), lat: f64, lon: f64) {
        assert!((got.0 - lat).abs() < 0.00002, "lat {} wanted {lat}", got.0);
        assert!((got.1 - lon).abs() < 0.00002, "lon {} wanted {lon}", got.1);
    }

    #[test]
    fn owners_google_maps_string() {
        let got = parse_coordinates("43°03'05.5\"N 106°35'34.2\"W").unwrap();
        near(got, 43.05153, -106.59283);
    }

    #[test]
    fn curly_quotes_primes_and_decimal_minutes() {
        let curly = parse_coordinates("43°03’05.5”N 106°35’34.2”W").unwrap();
        near(curly, 43.05153, -106.59283);
        let primes = parse_coordinates("43°03′05.5″N 106°35′34.2″W").unwrap();
        near(primes, 43.05153, -106.59283);
        let minutes = parse_coordinates("43°03.091666'N 106°35.57'W").unwrap();
        near(minutes, 43.0515278, -106.5928333);
    }

    #[test]
    fn decimals_with_comma_or_space_and_signs() {
        near(parse_coordinates("39.74, -105.00").unwrap(), 39.74, -105.00);
        near(parse_coordinates("39.74 -105.00").unwrap(), 39.74, -105.00);
        near(
            parse_coordinates("39.74 N, 105.00 W").unwrap(),
            39.74,
            -105.00,
        );
        let south = parse_coordinates("43°03'05.5\"S 106°35'34.2\"E").unwrap();
        near(south, -43.05153, 106.59283);
    }

    #[test]
    fn rejects_out_of_range_and_street_addresses() {
        assert!(parse_coordinates("91, 0").is_none());
        assert!(parse_coordinates("0, 181").is_none());
        assert!(parse_coordinates("91°0'0\"N 10°0'0\"E").is_none());
        assert!(parse_coordinates("4600 Silver Hill Rd, Washington, DC 20233").is_none());
        assert!(parse_coordinates("").is_none());
    }
}
