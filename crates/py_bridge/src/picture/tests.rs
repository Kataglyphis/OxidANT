use super::*;

#[path = "../../../inference/tests/common/mod.rs"]
mod common;

const CATS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/ModelANT/contracts/fixtures/two_cats.png"
));

/// A 2x1 JPEG whose EXIF names `orientation`.
fn turned(orientation: u8) -> Vec<u8> {
    let mut plain = Vec::new();
    image::RgbImage::new(2, 1)
        .write_to(&mut Cursor::new(&mut plain), image::ImageFormat::Jpeg)
        .unwrap();
    let mut exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0".to_vec();
    exif.extend([orientation, 0, 0, 0, 0, 0, 0]);
    let length = u16::try_from(exif.len() + 2).unwrap().to_be_bytes();
    [&plain[..2], &[0xff, 0xe1], &length, &exif, &plain[2..]].concat()
}

#[test]
fn the_photo_has_the_pixels_every_detector_gets() {
    let picture = read(CATS).unwrap();
    let (rgba, width, height) = common::photo();
    assert_eq!((picture.width, picture.height), (width, height));
    assert!(picture.rgba == rgba);
}

#[test]
fn a_phone_held_upright_gives_an_upright_picture() {
    let size = |orientation| {
        let picture = read(&turned(orientation)).unwrap();
        (picture.width, picture.height)
    };
    assert_eq!(size(1), (2, 1));
    assert_eq!(size(6), (1, 2));
}

#[test]
fn what_is_no_picture_is_said_in_words() {
    for (file, words) in [
        (b"not a picture".as_slice(), "no picture that can be read"),
        (&CATS[..CATS.len() / 2], "damaged"),
    ] {
        let error = read(file).err().unwrap();
        assert!(format!("{error:#}").contains(words), "{error:#}");
    }
}

#[test]
fn a_header_over_the_cap_is_refused() {
    assert!(fits(16384, 8192).is_ok());
    let error = fits(16384, 8193).unwrap_err();
    assert!(error.to_string().contains("16384x8193"), "{error}");
}
