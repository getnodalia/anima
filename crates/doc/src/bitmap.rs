//! Bitmaps: images in the document, kept as PNG data (what is saved) and decoded once, on first
//! use, into straight-alpha RGBA8 pixels for rendering. Shapes show them through
//! [`crate::Paint::Bitmap`]; an imported image is a rectangle filled with its bitmap.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::{Arc, OnceLock};

/// Unique id of a bitmap in the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BitmapId(pub u64);

/// Largest bitmap edge accepted (pixels).
pub const MAX_BITMAP_EDGE: u32 = 8192;

/// Decoded pixels: `width × height` straight-alpha RGBA8, row by row.
#[derive(Debug, PartialEq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Pixels {
    /// The pixel at `(x, y)`, clamped to the edges, as straight RGBA in `0..=1`.
    pub fn at(&self, x: i64, y: i64) -> [f32; 4] {
        let (w, h) = (i64::from(self.width.max(1)), i64::from(self.height.max(1)));
        let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
        let i = ((y * w + x) * 4) as usize;
        match self.rgba.get(i..i + 4) {
            Some(p) => [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0, p[3] as f32 / 255.0],
            None => [0.0; 4],
        }
    }
}

/// A bitmap in the document.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bitmap {
    pub id: BitmapId,
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// The image as PNG.
    #[serde(with = "base64_bytes")]
    pub png: Arc<Vec<u8>>,
    /// Allow Smoothing (ADR 0050): scaled or turned, the image is filtered between its pixels;
    /// off, each pixel stays a hard-edged square (pixel art). On unless a file says otherwise.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub smoothing: bool,
    #[serde(skip)]
    decoded: Arc<OnceLock<Option<Arc<Pixels>>>>,
}

fn yes() -> bool {
    true
}

fn is_yes(b: &bool) -> bool {
    *b
}

impl PartialEq for Bitmap {
    fn eq(&self, o: &Bitmap) -> bool {
        self.id == o.id
            && self.name == o.name
            && self.width == o.width
            && self.height == o.height
            && self.smoothing == o.smoothing
            && (Arc::ptr_eq(&self.png, &o.png) || self.png == o.png)
    }
}

impl Bitmap {
    /// A bitmap from PNG data. `None` when it isn't a readable PNG or is too large.
    pub fn from_png(id: BitmapId, name: impl Into<String>, png: Vec<u8>) -> Option<Bitmap> {
        let px = decode_png(&png)?;
        let (width, height) = (px.width, px.height);
        let decoded = OnceLock::new();
        let _ = decoded.set(Some(Arc::new(px)));
        Some(Bitmap { id, name: name.into(), width, height, png: Arc::new(png), smoothing: true, decoded: Arc::new(decoded) })
    }

    /// A bitmap from PNG or JPEG data (told apart by their signatures; JPEGs become PNG).
    pub fn from_image(id: BitmapId, name: impl Into<String>, data: Vec<u8>) -> Result<Bitmap, ImageError> {
        if data.starts_with(PNG_SIGNATURE) {
            return Bitmap::from_png(id, name, data).ok_or(ImageError::Unreadable);
        }
        // Keep the pixels already obtained from JPEG. Reopening the newly
        // encoded PNG would allocate and decode the same frame again.
        let px = jpeg_pixels(&data)?;
        Bitmap::from_rgba(id, name, px.width, px.height, px.rgba).ok_or(ImageError::Unreadable)
    }

    /// A bitmap from straight RGBA8 pixels, row by row (a decoded video frame, say). `None`
    /// when the size is empty, over [`MAX_BITMAP_EDGE`] or doesn't match the pixels.
    pub fn from_rgba(id: BitmapId, name: impl Into<String>, width: u32, height: u32, rgba: Vec<u8>) -> Option<Bitmap> {
        if width == 0 || height == 0 || width > MAX_BITMAP_EDGE || height > MAX_BITMAP_EDGE || rgba.len() != width as usize * height as usize * 4 {
            return None;
        }
        let png = encode_png(width, height, &rgba)?;
        let decoded = OnceLock::new();
        let _ = decoded.set(Some(Arc::new(Pixels { width, height, rgba })));
        Some(Bitmap { id, name: name.into(), width, height, png: Arc::new(png), smoothing: true, decoded: Arc::new(decoded) })
    }

    /// The decoded pixels (decoded once and shared by every clone). `None` for unreadable data.
    pub fn pixels(&self) -> Option<Arc<Pixels>> {
        self.decoded.get_or_init(|| decode_png(&self.png).map(Arc::new)).clone()
    }
}

/// Decodes PNG data to straight RGBA8, whatever its colour type and bit depth.
pub fn decode_png(data: &[u8]) -> Option<Pixels> {
    use nodalia_raster::png::{
        chunks,
        decode::{Decoder, Error},
    };
    let max_pixels = u64::from(MAX_BITMAP_EDGE).pow(2);
    // EXIF can also follow the pixels. Only take the direct path when
    // the metadata is unambiguous and no orientation change is needed.
    let upright = !chunks(data).any(|(kind, _)| kind == b"eXIf")
        || nodalia_raster::png::metadata::inspect(data, 8 << 20)
            .is_ok_and(|(_, meta)| meta.exif.as_deref().is_none_or(|tag| nodalia_image_codecs::exif_orientation(tag) == 1));
    if upright {
        match Decoder::new(data, max_pixels, max_pixels * 8) {
            Ok(reader) => {
                let (width, height) = reader.dimensions();
                if width > MAX_BITMAP_EDGE || height > MAX_BITMAP_EDGE {
                    return None;
                }
                // Packed palettes, Adam7 and deep channels all land directly
                // in the straight RGBA buffer the document keeps.
                return Some(Pixels { width, height, rgba: reader.rgba8(max_pixels * 4).ok()? });
            }
            Err(Error::Unsupported) => {}
            Err(_) => return None,
        }
    }
    let mut opts = nodalia_image_codecs::DecodeOptions::default();
    opts.limits.max_width = MAX_BITMAP_EDGE;
    opts.limits.max_height = MAX_BITMAP_EDGE;
    let img = nodalia_image_codecs::decode_as_with(nodalia_image_codecs::Format::Png, data, &opts).ok()?;
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 || width > MAX_BITMAP_EDGE || height > MAX_BITMAP_EDGE {
        return None;
    }
    Some(Pixels { width, height, rgba: img.to_rgba8() })
}

/// Why image data can't become a bitmap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// Neither PNG nor JPEG.
    UnknownFormat,
    /// A PNG or JPEG that doesn't decode.
    Unreadable,
    /// Empty, or wider or taller than [`MAX_BITMAP_EDGE`].
    BadSize,
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ImageError::UnknownFormat => "not a PNG or JPEG image",
            ImageError::Unreadable => "a damaged or unsupported image",
            ImageError::BadSize => "the image is empty or larger than 8192 px a side",
        })
    }
}

impl std::error::Error for ImageError {}

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// PNG or JPEG data as PNG: PNG passes through; JPEG is decoded and re-encoded losslessly.
pub fn image_to_png(data: Vec<u8>) -> Result<Vec<u8>, ImageError> {
    if data.starts_with(PNG_SIGNATURE) {
        return Ok(data);
    }
    let px = jpeg_pixels(&data)?;
    encode_png(px.width, px.height, &px.rgba).ok_or(ImageError::Unreadable)
}

fn jpeg_pixels(data: &[u8]) -> Result<Pixels, ImageError> {
    if !data.starts_with(&[0xff, 0xd8, 0xff]) {
        return Err(ImageError::UnknownFormat);
    }
    let mut opts = nodalia_image_codecs::DecodeOptions::default();
    opts.limits.max_width = MAX_BITMAP_EDGE;
    opts.limits.max_height = MAX_BITMAP_EDGE;
    let img = nodalia_image_codecs::decode_as_with(nodalia_image_codecs::Format::Jpeg, data, &opts).map_err(|_| ImageError::Unreadable)?;
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 || w > MAX_BITMAP_EDGE || h > MAX_BITMAP_EDGE {
        return Err(ImageError::BadSize);
    }
    Ok(Pixels { width: w, height: h, rgba: img.to_rgba8() })
}

/// Straight RGBA8 pixels as PNG.
fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    nodalia_raster::encode::rgba8(w, h, rgba, nodalia_raster::encode::Color::Untagged).ok()
}

/// Bytes as base64 text in files.
pub(crate) mod base64_bytes {
    use super::*;

    // Old documents may concatenate separately padded groups with whitespace.
    pub use nodalia_base64::{decode_padded_blocks as decode, encode};

    pub fn serialize<S: Serializer>(data: &Arc<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&nodalia_base64::display(data))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Arc<Vec<u8>>, D::Error> {
        struct Media;

        impl serde::de::Visitor<'_> for Media {
            type Value = Arc<Vec<u8>>;

            fn expecting(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                out.write_str("a Base64 image or sound")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Self::Value, E> {
                decode(text).map(Arc::new).ok_or_else(|| E::custom("bitmap data is not valid base64"))
            }
        }

        // Decode borrowed JSON text or the deserializer's temporary unescaped
        // buffer before it expires. Neither path needs an extra owned String.
        d.deserialize_str(Media)
    }
}

pub use base64_bytes::decode as base64_decode;
pub use base64_bytes::encode as base64_encode;

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
        encode_png(w, h, rgba).unwrap()
    }

    #[test]
    fn shared_base64_encoder_preserves_all_byte_remainders() {
        for (input, expected) in
            [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")]
        {
            assert_eq!(base64_bytes::encode(input.as_bytes()), expected);
        }
        let all: Vec<u8> = (0..=255).cycle().take(513).collect();
        for len in 0..=all.len() {
            let encoded = base64_bytes::encode(&all[..len]);
            assert_eq!(encoded.len(), len.div_ceil(3) * 4);
            assert_eq!(encoded.bytes().rev().take_while(|b| *b == b'=').count(), (3 - len % 3) % 3);
            assert_eq!(base64_bytes::decode(&encoded).as_deref(), Some(&all[..len]));
        }
    }

    #[test]
    fn bitmap_payload_reads_legacy_groups_and_writes_one_canonical_string() {
        let mut saved = serde_json::json!({"id": 7, "name": "icon", "width": 1, "height": 1, "png": "iQ= =\tUE4=\nRw=="});
        let bitmap: Bitmap = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(bitmap.png.as_slice(), b"\x89PNG");
        assert_eq!(serde_json::to_value(&bitmap).unwrap()["png"], "iVBORw==");
        for bad in ["Zg==Z", "Zg==A===", "iQ==AA=A", "AA-_", "iQ==\u{a0}"] {
            saved["png"] = serde_json::Value::from(bad);
            assert!(serde_json::from_value::<Bitmap>(saved.clone()).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn embedded_media_streams_to_json_and_accepts_borrowed_or_escaped_input() -> Result<(), serde_json::Error> {
        #[derive(Default)]
        struct Output {
            largest: usize,
            bytes: Vec<u8>,
        }

        impl std::io::Write for Output {
            fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
                self.largest = self.largest.max(data.len());
                self.bytes.extend_from_slice(data);
                Ok(data.len())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let bytes: Vec<u8> = (0..=255).cycle().take(65_537).collect();
        let image: Bitmap = serde_json::from_value(serde_json::json!({
            "id": 8, "width": 1, "height": 1, "name": "sample", "png": base64_encode(&bytes)
        }))?;
        let mut output = Output::default();
        serde_json::to_writer(&mut output, &image)?;
        assert!(output.largest <= 1024);
        assert_eq!(serde_json::from_slice::<Bitmap>(&output.bytes)?, image);
        assert_eq!(serde_json::from_reader::<_, Bitmap>(&output.bytes[..])?, image);
        let source = r#"{"id":2,"name":"cue","format":"wav","rate":8000,"channels":1,"frames":0,"data":"YQ==\nYg=="}"#;
        let sound: crate::Sound = serde_json::from_str(source)?;
        assert_eq!(sound.data.as_slice(), b"ab");
        assert_eq!(serde_json::to_value(sound)?["data"], "YWI=");
        Ok(())
    }

    #[test]
    fn base64_round_trips() {
        for data in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar", &[0, 255, 128, 7, 9]] {
            let e = base64_bytes::encode(data);
            assert_eq!(base64_bytes::decode(&e).as_deref(), Some(data), "{e}");
        }
        assert_eq!(base64_bytes::encode(b"foobar"), "Zm9vYmFy");
        assert!(base64_bytes::decode("abc").is_none());
        assert!(base64_bytes::decode("ab$=").is_none());
    }

    #[test]
    fn static_png_keeps_deep_rounding_and_enforces_the_edge_limit() {
        use nodalia_raster::encode::{Color, Layout, samples8, samples16};
        let mut png = samples16(2, 1, Layout::GrayAlpha, &[128, 0, 129, 32768], Color::Untagged).unwrap();
        assert_eq!(decode_png(&png).unwrap().rgba, [0, 0, 0, 0, 1, 1, 1, 128]);
        let crc = png.len() - 13;
        png[crc] ^= 1;
        assert!(decode_png(&png).is_none());
        let w = MAX_BITMAP_EDGE + 1;
        let wide = samples8(w, 1, Layout::Gray, &vec![0; w as usize], Color::Untagged).unwrap();
        assert!(decode_png(&wide).is_none());
    }

    #[test]
    fn png_with_orientation_keeps_the_original_bytes_and_upright_pixels() {
        let pixels = [17, 20, 13, 0, 100, 200, 30, 255];
        let mut png = png_of(2, 1, &pixels);
        // Little-endian TIFF orientation 6 rotates this row clockwise.
        let exif = b"\0\0\0\x1aeXIfII*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0\xb7H\x11)";
        png.splice(33..33, exif.iter().copied());
        let b = Bitmap::from_png(BitmapId(3), "upright", png.clone()).unwrap();
        assert_eq!((b.width, b.height), (1, 2));
        assert_eq!(b.pixels().unwrap().rgba, pixels);
        assert_eq!(b.png.as_slice(), png);
    }

    #[test]
    fn imported_pixels_survive_reopening_the_embedded_png() {
        let data = vec![237, 7, 99, 0, 123, 45, 67, 128];
        let b = Bitmap::from_rgba(BitmapId(1), "alpha", 2, 1, data.clone()).unwrap();
        assert_eq!(decode_png(&b.png).unwrap().rgba, data);

        use nodalia_image_codecs::{ChannelLayout, EncodeOptions, Format, Image, encode};
        let rgb = Image::from_u8(2, 1, ChannelLayout::Rgb, vec![61, 93, 125, 32, 90, 245]).unwrap();
        let jpeg = encode(&rgb, Format::Jpeg, &EncodeOptions::default()).unwrap();
        let b = Bitmap::from_image(BitmapId(2), "photo", jpeg.clone()).unwrap();
        assert_eq!(b.png.as_slice(), image_to_png(jpeg).unwrap());
        assert_eq!(decode_png(&b.png).unwrap().rgba, b.pixels().unwrap().rgba);
        assert_eq!(Bitmap::from_image(BitmapId(3), "bad", vec![0xff, 0xd8, 0xff]).err(), Some(ImageError::Unreadable));
    }

    #[test]
    fn bitmaps_decode_once_and_survive_a_save() {
        let px = [255, 0, 0, 255, 0, 255, 0, 128];
        let b = Bitmap::from_png(BitmapId(3), "two", png_of(2, 1, &px)).unwrap();
        assert_eq!((b.width, b.height), (2, 1));
        let p = b.pixels().unwrap();
        assert_eq!(p.rgba, px);
        assert_eq!(p.at(1, 0), [0.0, 1.0, 0.0, 128.0 / 255.0]);
        assert_eq!(p.at(-5, 9), [1.0, 0.0, 0.0, 1.0], "clamped to the edge");
        let json = serde_json::to_string(&b).unwrap();
        let back: Bitmap = serde_json::from_str(&json).unwrap();
        assert_eq!(back, b);
        assert_eq!(back.pixels().unwrap().rgba, px, "decoded again after loading");
        assert!(Bitmap::from_png(BitmapId(1), "x", b"not a png".to_vec()).is_none());
        // Images in general: PNG passes through, other formats are told apart from damage.
        assert_eq!(Bitmap::from_image(BitmapId(4), "y", png_of(2, 1, &px)).unwrap().pixels().unwrap().rgba, px);
        assert_eq!(image_to_png(b"GIF89a".to_vec()).err(), Some(ImageError::UnknownFormat));
        assert_eq!(image_to_png(vec![0xff, 0xd8, 0xff, 0xe0, 0, 1]).err(), Some(ImageError::Unreadable));
    }
}
