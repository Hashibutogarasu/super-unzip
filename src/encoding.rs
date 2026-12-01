use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::Encoding;

pub struct NameDecoder {
    fallback: &'static Encoding,
}

impl NameDecoder {
    pub fn detect<'a>(names: impl IntoIterator<Item = &'a [u8]>) -> Self {
        let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
        for name in names.into_iter().filter(|name| !is_utf8(name)) {
            detector.feed(name, false);
        }
        detector.feed(b"", true);
        Self {
            fallback: detector.guess(None, Utf8Detection::Deny),
        }
    }

    pub fn decode(&self, raw: &[u8]) -> String {
        match std::str::from_utf8(raw) {
            Ok(name) => name.to_owned(),
            Err(_) => self.fallback.decode_without_bom_handling(raw).0.into_owned(),
        }
    }
}

fn is_utf8(bytes: &[u8]) -> bool {
    std::str::from_utf8(bytes).is_ok()
}
