use image::ImageFormat;
use model::Media;
use quick_xml::events::Event;

/// What kind of picture bytes are, whatever the file is called; `None` when ink serves no such picture. What is
/// removed from a photo depends on this, so a JPEG called `.avif` loses its metadata like any other.
pub fn sniff(bytes: &[u8]) -> Option<Media> {
    match image::guess_format(bytes) {
        Ok(ImageFormat::Jpeg) => Some(Media::Jpeg),
        Ok(ImageFormat::Png) => Some(Media::Png),
        Ok(ImageFormat::WebP) => Some(Media::Webp),
        Ok(ImageFormat::Avif) => Some(Media::Avif),
        Ok(ImageFormat::Gif) => Some(Media::Gif),
        Ok(_) => None,
        Err(_) => draws(bytes).then_some(Media::Svg),
    }
}

/// Whether it is XML whose first element is an `svg`.
fn draws(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else { return false };
    let mut reader = quick_xml::Reader::from_str(text);
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag) | Event::Empty(tag)) => return tag.local_name().as_ref() == "svg",
            Ok(Event::Text(text)) if !text.trim_ascii().is_empty() => return false,
            Ok(Event::Eof) | Err(_) => return false,
            Ok(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use model::Media;

    use super::sniff;

    #[test]
    fn a_picture_is_what_its_bytes_say() {
        assert_eq!(sniff(b"\xff\xd8\xff\xe0rest"), Some(Media::Jpeg));
        assert_eq!(sniff(b"GIF89a"), Some(Media::Gif));
        assert_eq!(sniff(b"<?xml version=\"1.0\"?>\n<!-- hi -->\n<svg xmlns=\"x\"/>"), Some(Media::Svg));
        assert_eq!(sniff(b"<s:svg xmlns:s=\"x\"></s:svg>"), Some(Media::Svg));
        for other in [&b"<html><svg/></html>"[..], b"svg", b"", b"BM\0\0", b"\xff\xfe<svg/>"] {
            assert_eq!(sniff(other), None, "{other:?}");
        }
    }
}
