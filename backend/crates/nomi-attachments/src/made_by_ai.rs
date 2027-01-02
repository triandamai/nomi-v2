const SAYS_AI: &[u8] = b"AlgorithmicMedia";
const XMP_IN_JPEG: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const XMP_IN_PNG: &[u8] = b"XML:com.adobe.xmp\0\0\0\0\0";
const JUMBF_IN_JPEG: &[u8] = b"JP";
const FIRST_JUMBF_BOX: &[u8] = b"JP\0\x01";
const BOX_HEADER: usize = 8;
const MOST_JUMBF_IN_A_SEGMENT: usize = 65_000;

const JPEG_START: &[u8] = &[0xFF, 0xD8];
const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n";
const AI_NOTE: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:Iptc4xmpExt="http://iptc.org/std/Iptc4xmpExt/2008-02-29/" Iptc4xmpExt:DigitalSourceType="http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia"/></rdf:RDF></x:xmpmeta>"#;

const JFIF: u8 = 0xE0;
const XMP: u8 = 0xE1;
const JUMBF: u8 = 0xEB;
const PIXELS: u8 = 0xDA;

pub(crate) fn label_of(original: &[u8]) -> Vec<u8> {
    let label = if original.starts_with(PNG_START) { label_of_png(original) } else { label_of_jpeg(original) };
    let says_ai = !label.is_empty() && original.windows(SAYS_AI.len()).any(|words| words == SAYS_AI);
    if says_ai { label } else { Vec::new() }
}

pub(crate) fn put_on(mut jpeg: Vec<u8>, label: Vec<u8>) -> Vec<u8> {
    let header = segments(&jpeg).next().filter(|(marker, _)| *marker == JFIF).map_or(0, |(_, segment)| segment.len());
    let after_header = JPEG_START.len() + header;
    jpeg.splice(after_header..after_header, label);
    jpeg
}

pub(crate) fn note_of(original: &[u8]) -> Option<&'static str> {
    (!label_of(original).is_empty()).then_some(AI_NOTE)
}

fn label_of_jpeg(jpeg: &[u8]) -> Vec<u8> {
    let is_label = |marker: u8, content: &[u8]| (marker == XMP && content.starts_with(XMP_IN_JPEG)) || (marker == JUMBF && content.starts_with(JUMBF_IN_JPEG));
    segments(jpeg).filter(|(marker, segment)| is_label(*marker, &segment[4..])).flat_map(|(_, segment)| segment).copied().collect()
}

fn label_of_png(png: &[u8]) -> Vec<u8> {
    chunks(png)
        .flat_map(|(kind, content)| match kind {
            b"iTXt" => content.strip_prefix(XMP_IN_PNG).and_then(|note| segment(XMP, &[XMP_IN_JPEG, note])).unwrap_or_default(),
            b"caBX" => jumbf_segments(content),
            _ => Vec::new(),
        })
        .collect()
}

fn jumbf_segments(whole: &[u8]) -> Vec<u8> {
    let Some((header, content)) = whole.split_at_checked(BOX_HEADER) else { return Vec::new() };
    (1u32..).zip(content.chunks(MOST_JUMBF_IN_A_SEGMENT)).filter_map(|(number, part)| segment(JUMBF, &[FIRST_JUMBF_BOX, &number.to_be_bytes(), header, part])).flatten().collect()
}

fn segment(marker: u8, parts: &[&[u8]]) -> Option<Vec<u8>> {
    let content = parts.concat();
    let length = u16::try_from(content.len() + 2).ok()?.to_be_bytes();
    Some([&[0xFF, marker], &length[..], &content].concat())
}

fn segments(jpeg: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    let mut rest = jpeg.strip_prefix(JPEG_START).unwrap_or_default();
    std::iter::from_fn(move || {
        let &[0xFF, marker, high, low, ..] = rest else { return None };
        let (segment, after) = rest.split_at_checked(2 + usize::from(u16::from_be_bytes([high, low])))?;
        rest = after;
        (marker != PIXELS && segment.len() >= 4).then_some((marker, segment))
    })
}

fn chunks(png: &[u8]) -> impl Iterator<Item = (&[u8; 4], &[u8])> {
    const CHECKSUM: usize = 4;
    let mut rest = png.strip_prefix(PNG_START).unwrap_or_default();
    std::iter::from_fn(move || {
        let (length, after) = rest.split_first_chunk::<4>()?;
        let (kind, after) = after.split_first_chunk::<4>()?;
        let (content, after) = after.split_at_checked(usize::try_from(u32::from_be_bytes(*length)).ok()?)?;
        rest = after.get(CHECKSUM..)?;
        Some((kind, content))
    })
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

    use crate::{cut_out, extract, light_jpeg, small_jpeg, sniff};

    const AI: &str = "http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia";
    const XMP: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
    const NUMBERED: usize = 8;

    fn picture(format: ImageFormat) -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::from_pixel(900, 600, Rgb([140, 90, 40]))).write_to(&mut Cursor::new(&mut bytes), format).unwrap();
        bytes
    }

    fn segment(marker: u8, content: &[u8]) -> Vec<u8> {
        [&[0xFF, marker], &u16::try_from(content.len() + 2).unwrap().to_be_bytes()[..], content].concat()
    }

    fn jumbf(length: usize) -> Vec<u8> {
        let inside: Vec<u8> = (0..length).map(|n| (n % 251) as u8).collect();
        [&u32::try_from(length + 8).unwrap().to_be_bytes()[..], b"jumb", &inside].concat()
    }

    fn jpeg_with(segments: &[Vec<u8>]) -> Vec<u8> {
        let plain = picture(ImageFormat::Jpeg);
        [&plain[..2], &segments.concat(), &plain[2..]].concat()
    }

    fn png_with(chunks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
        const AFTER_HEADER: usize = 33;
        let plain = picture(ImageFormat::Png);
        let mut png = plain[..AFTER_HEADER].to_vec();
        for (kind, content) in chunks {
            png.extend(u32::try_from(content.len()).unwrap().to_be_bytes());
            png.extend(*kind);
            png.extend(content);
            png.extend(checksum(&[&kind[..], content].concat()).to_be_bytes());
        }
        png.extend(&plain[AFTER_HEADER..]);
        png
    }

    #[test]
    fn a_cut_out_still_says_that_ai_made_it() {
        let note = [b"XML:com.adobe.xmp\0\0\0\0\0", AI.as_bytes()].concat();
        let on_green = |chunks: &[(&[u8; 4], Vec<u8>)]| {
            let mut plain = Vec::new();
            let box_on_green = RgbImage::from_fn(90, 60, |x, y| if (20..70).contains(&x) && (10..50).contains(&y) { Rgb([30, 30, 32]) } else { Rgb([0, 250, 20]) });
            DynamicImage::ImageRgb8(box_on_green).write_to(&mut Cursor::new(&mut plain), ImageFormat::Png).unwrap();
            [&plain[..33], &png_with(chunks)[33..png_with(chunks).len() - picture(ImageFormat::Png).len() + 33], &plain[33..]].concat()
        };
        let signed = [jumbf(40), AI.as_bytes().to_vec()].concat();
        for label in [(b"iTXt", note), (b"caBX", signed)] {
            let noted = cut_out(&on_green(&[label]), (1, 1), usize::MAX).unwrap();
            assert!(holds(&noted, AI.as_bytes()));
            assert_eq!(image::load_from_memory(&noted).unwrap().to_rgba8().dimensions(), (50, 50));
        }
        let plain = cut_out(&on_green(&[]), (1, 1), usize::MAX).unwrap();
        assert!(!holds(&plain, b"XMP "));
    }

    fn checksum(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(u32::MAX, |sum, byte| (0..8).fold(sum ^ u32::from(*byte), |sum, _| if sum & 1 == 1 { (sum >> 1) ^ 0xEDB8_8320 } else { sum >> 1 }))
    }

    fn holds(file: &[u8], part: &[u8]) -> bool {
        file.windows(part.len()).any(|window| window == part)
    }

    fn segments_of(jpeg: &[u8], wanted: u8) -> Vec<Vec<u8>> {
        let (mut at, mut found) = (2, Vec::new());
        while jpeg[at + 1] != 0xDA {
            let length = usize::from(u16::from_be_bytes([jpeg[at + 2], jpeg[at + 3]]));
            if jpeg[at + 1] == wanted {
                found.push(jpeg[at + 4..at + 2 + length].to_vec());
            }
            at += 2 + length;
        }
        found
    }

    #[test]
    fn a_smaller_jpeg_still_says_it_was_made_by_ai() {
        let says_so = segment(0xE1, &[XMP, AI.as_bytes()].concat());
        let signed = segment(0xEB, &[b"JP\0\x01\0\0\0\x01", &jumbf(300)[..]].concat());
        let original = jpeg_with(&[says_so.clone(), signed.clone()]);
        for smaller in [light_jpeg(&original, 400, 200_000).unwrap(), small_jpeg(&original, 400).unwrap(), extract(&original, &sniff(&original, "kopi.jpg", "image/jpeg", false).unwrap()).preview_jpeg.unwrap()] {
            assert!(holds(&smaller, &says_so), "the note is gone");
            assert!(holds(&smaller, &signed), "the signed part is gone");
            assert!(image::load_from_memory(&smaller).is_ok());
            assert_eq!(&smaller[..4], [0xFF, 0xD8, 0xFF, 0xE0], "a JPEG begins with its own header");
        }
    }

    #[test]
    fn the_label_of_a_png_moves_into_the_jpeg() {
        let note = [b"XML:com.adobe.xmp\0\0\0\0\0", AI.as_bytes()].concat();
        let smaller = light_jpeg(&png_with(&[(b"iTXt", note), (b"caBX", jumbf(300))]), 400, 200_000).unwrap();
        assert_eq!(segments_of(&smaller, 0xE1), [[XMP, AI.as_bytes()].concat()]);
        assert_eq!(segments_of(&smaller, 0xEB), [[b"JP\0\x01\0\0\0\x01", &jumbf(300)[..]].concat()]);
        assert!(image::load_from_memory(&smaller).is_ok());
    }

    #[test]
    fn a_long_signed_part_is_split_into_numbered_segments() {
        let signed = jumbf(150_000);
        let smaller = light_jpeg(&png_with(&[(b"iTXt", [b"XML:com.adobe.xmp\0\0\0\0\0", AI.as_bytes()].concat()), (b"caBX", signed.clone())]), 400, 200_000).unwrap();
        let parts = segments_of(&smaller, 0xEB);
        assert_eq!(parts.iter().map(|part| part[..NUMBERED].to_vec()).collect::<Vec<_>>(), [b"JP\0\x01\0\0\0\x01", b"JP\0\x01\0\0\0\x02", b"JP\0\x01\0\0\0\x03"]);
        assert!(parts.iter().all(|part| part[NUMBERED..NUMBERED + 8] == signed[..8]), "each one repeats the size and kind of the whole");
        assert_eq!(parts.iter().flat_map(|part| part[NUMBERED + 8..].to_vec()).collect::<Vec<_>>(), signed[8..]);
    }

    #[test]
    fn the_words_may_sit_where_the_signed_part_is_split() {
        const SPLIT_AT: usize = 8 + super::MOST_JUMBF_IN_A_SEGMENT;
        for words_start in [SPLIT_AT - 10, SPLIT_AT - AI.len() + 10] {
            let mut signed = jumbf(70_000);
            signed[words_start..][..AI.len()].copy_from_slice(AI.as_bytes());
            let smaller = light_jpeg(&png_with(&[(b"caBX", signed)]), 400, 200_000).unwrap();
            assert_eq!(segments_of(&smaller, 0xEB).len(), 2);
        }
    }

    #[test]
    fn the_label_counts_towards_the_size_aimed_for() {
        let mut noise = 7u32;
        let busy = RgbImage::from_fn(900, 600, |_, _| {
            noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            Rgb([(noise >> 24) as u8, (noise >> 16) as u8, (noise >> 8) as u8])
        });
        let mut plain = Vec::new();
        DynamicImage::ImageRgb8(busy).write_to(&mut Cursor::new(&mut plain), ImageFormat::Jpeg).unwrap();
        let labels = [segment(0xE1, &[XMP, AI.as_bytes()].concat()), segment(0xEB, &[b"JP\0\x01\0\0\0\x01", &jumbf(60_000)[..]].concat())].concat();
        let original = [&plain[..2], &labels, &plain[2..]].concat();
        let aim = light_jpeg(&plain, 900, usize::MAX).unwrap().len() + 1_000;
        let smaller = light_jpeg(&original, 900, aim).unwrap();
        assert!(smaller.len() <= aim, "{} is over {aim}", smaller.len());
    }

    #[test]
    fn a_persons_own_photo_takes_nothing_along() {
        let place = segment(0xE1, &[XMP, b"exif:GPSLatitude=6,54.9S"].concat());
        let signed = segment(0xEB, &[b"JP\0\x01\0\0\0\x01", &jumbf(300)[..]].concat());
        let smaller = light_jpeg(&jpeg_with(&[place, signed]), 400, 200_000).unwrap();
        assert!(segments_of(&smaller, 0xE1).is_empty() && segments_of(&smaller, 0xEB).is_empty());
    }

    #[test]
    fn a_broken_label_never_costs_the_picture() {
        let plain = picture(ImageFormat::Jpeg);
        let cut_off = [&plain[..2], &[0xFF, 0xE1, 0xFF, 0xFF][..], AI.as_bytes()].concat();
        for broken in [&cut_off, &png_with(&[])[..40], b""] {
            assert!(super::label_of(broken).is_empty());
        }
        assert_eq!(super::put_on(plain.clone(), Vec::new()), plain);
    }
}
