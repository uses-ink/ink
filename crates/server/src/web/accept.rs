use axum::http::{HeaderMap, header};
use model::Codec;
use winnow::ascii::{Caseless, float, space0};
use winnow::combinator::{delimited, opt, preceded, separated};
use winnow::token::take_while;
use winnow::{Parser, Result};

/// The compressions a browser takes, by how much it wants each, from 0 to 1.
pub struct Accept(Vec<(Wanted, f32)>);

/// What a weight is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wanted {
    One(Codec),
    /// `*`: every one it does not name.
    Rest,
}

impl Accept {
    /// Reads `Accept-Encoding`; one that is not written as RFC 9110 has it asks for nothing, nor does a compression
    /// ink has not.
    pub fn of(headers: &HeaderMap) -> Self {
        let values = headers.get_all(header::ACCEPT_ENCODING).iter();
        Self(values.filter_map(|value| list.parse(value.to_str().ok()?).ok()).flatten().collect())
    }

    /// The one of `offered` it wants most, the first of equals; `None` when it wants none.
    pub fn best(&self, offered: &[Codec]) -> Option<Codec> {
        let mut best: Option<(Codec, f32)> = None;
        for &codec in offered {
            let weight = self.weight(Wanted::One(codec)).or_else(|| self.weight(Wanted::Rest)).unwrap_or(0.0);
            if weight > best.map_or(0.0, |(_, most)| most) {
                best = Some((codec, weight));
            }
        }
        best.map(|(codec, _)| codec)
    }

    fn weight(&self, wanted: Wanted) -> Option<f32> {
        self.0.iter().find(|(known, _)| *known == wanted).map(|(_, weight)| *weight)
    }
}

/// `gzip;q=0.8, br, *;q=0`, where a place between commas may be empty.
fn list(from: &mut &str) -> Result<Vec<(Wanted, f32)>> {
    let coding = delimited(space0, opt(coding), space0);
    let mut codings = separated(0.., coding, ',')
        .map(|codings: Vec<Option<_>>| codings.into_iter().flatten().filter_map(|(wanted, q)| Some((wanted?, q))));
    codings.parse_next(from).map(Iterator::collect)
}

/// One name and its weight. A weight that is not given is 1.
fn coding(from: &mut &str) -> Result<(Option<Wanted>, f32)> {
    let name = take_while(1.., |c: char| c.is_ascii_graphic() && !matches!(c, ',' | ';'));
    let wanted =
        name.map(|name: &str| if name == "*" { Some(Wanted::Rest) } else { Codec::coded(name).map(Wanted::One) });
    let weight = preceded((space0, ';', space0, Caseless("q=")), float.verify(|weight| (0.0..=1.0).contains(weight)));
    (wanted, opt(weight).map(|weight| weight.unwrap_or(1.0))).parse_next(from)
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header};
    use model::Codec;
    use strum::VariantArray;

    use super::Accept;

    fn best(value: &'static str) -> Option<Codec> {
        let headers = HeaderMap::from_iter([(header::ACCEPT_ENCODING, HeaderValue::from_static(value))]);
        Accept::of(&headers).best(Codec::VARIANTS)
    }

    #[test]
    fn a_browser_gets_the_compression_it_wants_most() {
        assert_eq!(best("gzip, deflate, br, zstd"), Some(Codec::Brotli));
        assert_eq!(best("br;q=0.2, GZIP;q=0.8"), Some(Codec::Gzip));
        assert_eq!(best(",br ; Q=0, ,*;q=0.5,"), Some(Codec::Gzip));
        for none in ["", "identity", "deflate", "br;q=0", "*;q=0", "br;q=2", "br;level=4", "br gzip"] {
            assert_eq!(best(none), None, "{none}");
        }
        assert_eq!(Accept::of(&HeaderMap::new()).best(Codec::VARIANTS), None);
        assert_eq!(best("br"), Some(Codec::Brotli));
    }
}
