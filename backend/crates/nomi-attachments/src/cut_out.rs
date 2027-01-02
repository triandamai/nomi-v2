use std::collections::VecDeque;

use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};
use image_webp::{ColorType, WebPEncoder};

use crate::made_by_ai;

pub const MOST_BYTES_OF_A_CUT_OUT: usize = 400 * 1024;

const SIDE_OF_A_LIGHT_CUT_OUT: [u32; 4] = [1200, 1000, 850, 700];
const STEPS_BETWEEN_SHADES: [u8; 3] = [1, 2, 4];
const WEAKEST_GROUND: f32 = 90.0;
const LEAST_GROUND_ON_THE_EDGE: f32 = 0.5;
const SURELY_GROUND: f32 = 0.88;
const GROUND_IN_THE_SHADE: f32 = 0.5;
const SURELY_SUBJECT: f32 = 0.1;
const SPILL_REACHES: u32 = 90;
const LEAST_SUBJECT: f32 = 0.02;
const MOST_SUBJECT: f32 = 0.97;
const BARELY_SEEN: u8 = 12;
const SHOWN_ON: f32 = 225.0;
const SHOWN_SIDE: u32 = 1000;

#[derive(Clone, Copy)]
enum Ground {
    Green,
    Magenta,
}

impl Ground {
    fn strength(self, colour: [f32; 3]) -> f32 {
        let [red, green, blue] = colour;
        match self {
            Ground::Green => green - red.max(blue),
            Ground::Magenta => red.min(blue) - green,
        }
    }

    fn without_spill(self, [red, green, blue]: [f32; 3]) -> [f32; 3] {
        let too_much = self.strength([red, green, blue]).max(0.0);
        match self {
            Ground::Green => [red, green - too_much, blue],
            Ground::Magenta => [red - too_much, green, blue - too_much],
        }
    }
}

pub fn cut_out(original: &[u8], shape: (u32, u32), aim_for_bytes: usize) -> Option<Vec<u8>> {
    let subject = lifted(&image::load_from_memory(original).ok()?.to_rgb8())?;
    let whole = standing_in(&subject, shape);
    let note = made_by_ai::note_of(original);
    let mut lightest = None;
    for side in SIDE_OF_A_LIGHT_CUT_OUT {
        let fitted = DynamicImage::ImageRgba8(whole.clone());
        let fitted = if whole.width().max(whole.height()) > side { fitted.resize(side, side, image::imageops::FilterType::Triangle) } else { fitted }.to_rgba8();
        for step in STEPS_BETWEEN_SHADES {
            let webp = webp_of(&fitted, step, note)?;
            if webp.len() <= aim_for_bytes {
                return Some(webp);
            }
            lightest = Some(webp);
        }
    }
    lightest
}

pub fn shown_on_grey(cut_out: &[u8]) -> Option<Vec<u8>> {
    let picture = image::load_from_memory(cut_out).ok()?.thumbnail(SHOWN_SIDE, SHOWN_SIDE).to_rgba8();
    let flat = RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
        let Rgba([red, green, blue, alpha]) = *picture.get_pixel(x, y);
        let share = f32::from(alpha) / 255.0;
        Rgb([red, green, blue].map(|part| (f32::from(part) * share + SHOWN_ON * (1.0 - share)).round() as u8))
    });
    crate::extract::jpeg_of(&DynamicImage::ImageRgb8(flat), 85)
}

fn lifted(picture: &RgbImage) -> Option<RgbaImage> {
    let (width, height) = picture.dimensions();
    let colour = |at: usize| picture.as_raw()[at * 3..at * 3 + 3].iter().map(|part| f32::from(*part)).collect::<Vec<_>>().try_into().unwrap_or([0.0; 3]);
    let (ground, ground_colour) = ground_of(width, height, colour)?;
    let full = ground.strength(ground_colour);
    let count = (width * height) as usize;
    let share: Vec<f32> = (0..count).map(|at| (ground.strength(colour(at)) / full).clamp(0.0, 1.0)).collect();
    let loose = touched_by_ground(&share, width, height);
    let near = near_the_ground(&share, width, height);
    let mut pixels = Vec::with_capacity(count * 4);
    let mut kept = 0.0;
    for at in 0..count {
        let seen = if loose[at] || (near[at] && share[at] > SURELY_SUBJECT) { (1.0 - share[at] / SURELY_GROUND).clamp(0.0, 1.0) } else { 1.0 };
        kept += seen;
        let own = match seen {
            0.0 => [0.0; 3],
            1.0 if !near[at] => colour(at),
            1.0 => ground.without_spill(colour(at)),
            _ => {
                let mixed = colour(at);
                ground.without_spill(std::array::from_fn(|part| ((mixed[part] - (1.0 - seen) * ground_colour[part]) / seen).clamp(0.0, 255.0)))
            }
        };
        pixels.extend(own.map(|part| part.round() as u8));
        pixels.push((seen * 255.0).round() as u8);
    }
    let kept = kept / count as f32;
    (LEAST_SUBJECT..=MOST_SUBJECT).contains(&kept).then(|| RgbaImage::from_raw(width, height, pixels)).flatten()
}

fn ground_of(width: u32, height: u32, colour: impl Fn(usize) -> [f32; 3]) -> Option<(Ground, [f32; 3])> {
    let edge: Vec<[f32; 3]> = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).filter(|(x, y)| *x == 0 || *y == 0 || *x == width - 1 || *y == height - 1).map(|(x, y)| colour((y * width + x) as usize)).collect();
    [Ground::Green, Ground::Magenta].into_iter().find_map(|ground| {
        let strongest = edge.iter().map(|at| ground.strength(*at)).fold(0.0, f32::max);
        let same: Vec<&[f32; 3]> = edge.iter().filter(|at| ground.strength(**at) >= WEAKEST_GROUND.max(strongest * 0.6)).collect();
        let much = same.len() as f32 >= edge.len() as f32 * LEAST_GROUND_ON_THE_EDGE;
        much.then(|| (ground, std::array::from_fn(|part| same.iter().map(|at| at[part]).sum::<f32>() / same.len() as f32)))
    })
}

fn beside(at: usize, width: u32, height: u32) -> impl Iterator<Item = usize> {
    let (x, y) = (at as u32 % width, at as u32 / width);
    [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)].into_iter().filter(move |(x, y)| *x < width && *y < height).map(move |(x, y)| (y * width + x) as usize)
}

fn touched_by_ground(share: &[f32], width: u32, height: u32) -> Vec<bool> {
    let mut touched: Vec<bool> = share.iter().map(|share| *share >= SURELY_GROUND).collect();
    let mut next: VecDeque<usize> = (0..share.len()).filter(|at| touched[*at]).collect();
    while let Some(at) = next.pop_front() {
        for other in beside(at, width, height) {
            if !touched[other] && share[other] > SURELY_SUBJECT {
                touched[other] = true;
                next.push_back(other);
            }
        }
    }
    touched
}

fn near_the_ground(share: &[f32], width: u32, height: u32) -> Vec<bool> {
    let reach = (width.max(height) / SPILL_REACHES).max(2);
    let mut steps: Vec<u32> = share.iter().map(|share| if *share >= GROUND_IN_THE_SHADE { 0 } else { u32::MAX }).collect();
    let mut next: VecDeque<usize> = (0..share.len()).filter(|at| steps[*at] == 0).collect();
    while let Some(at) = next.pop_front() {
        for other in beside(at, width, height) {
            if steps[other] == u32::MAX && steps[at] < reach {
                steps[other] = steps[at] + 1;
                next.push_back(other);
            }
        }
    }
    steps.into_iter().map(|steps| steps != u32::MAX).collect()
}

fn standing_in(subject: &RgbaImage, (across, down): (u32, u32)) -> RgbaImage {
    let seen = || subject.enumerate_pixels().filter(|(_, _, pixel)| pixel[3] > BARELY_SEEN);
    let left = seen().map(|(x, _, _)| x).min().unwrap_or(0);
    let right = seen().map(|(x, _, _)| x).max().unwrap_or(0);
    let top = seen().map(|(_, y, _)| y).min().unwrap_or(0);
    let bottom = seen().map(|(_, y, _)| y).max().unwrap_or(0);
    let (width, height) = (right - left + 1, bottom - top + 1);
    let (frame_width, frame_height) = if width * down > height * across { (width, (width * down).div_ceil(across)) } else { ((height * across).div_ceil(down), height) };
    let mut frame = RgbaImage::new(frame_width, frame_height);
    let only_it = image::imageops::crop_imm(subject, left, top, width, height).to_image();
    image::imageops::replace(&mut frame, &only_it, i64::from((frame_width - width) / 2), i64::from(frame_height - height));
    frame
}

fn webp_of(picture: &RgbaImage, step: u8, note: Option<&str>) -> Option<Vec<u8>> {
    let mut calm = picture.clone();
    for pixel in calm.pixels_mut() {
        let Rgba([red, green, blue, alpha]) = *pixel;
        *pixel = if alpha == 0 { Rgba([0; 4]) } else { Rgba([red / step * step, green / step * step, blue / step * step, alpha]) };
    }
    let mut webp = Vec::new();
    let mut encoder = WebPEncoder::new(&mut webp);
    if let Some(note) = note {
        encoder.set_xmp_metadata(note.into());
    }
    encoder.encode(&calm, calm.width(), calm.height(), ColorType::Rgba8).ok().map(|()| webp)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::ImageFormat;

    use super::*;

    const GREEN: [u8; 3] = [0, 250, 20];
    const MAGENTA: [u8; 3] = [250, 10, 245];
    const SQUARE: (u32, u32) = (1, 1);

    fn png(picture: RgbImage) -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb8(picture).write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png).unwrap();
        bytes
    }

    fn ring_on(ground: [u8; 3], ring: [u8; 3]) -> Vec<u8> {
        png(RgbImage::from_fn(300, 200, |x, y| {
            let away = ((x as f32 - 150.0).powi(2) + (y as f32 - 100.0).powi(2)).sqrt();
            let covers = (80.5 - away).clamp(0.0, 1.0) * (away - 39.5).clamp(0.0, 1.0);
            Rgb(std::array::from_fn(|part| (f32::from(ring[part]) * covers + f32::from(ground[part]) * (1.0 - covers)).round() as u8))
        }))
    }

    fn opened(webp: &[u8]) -> RgbaImage {
        image::load_from_memory(webp).unwrap().to_rgba8()
    }

    #[test]
    fn the_ground_is_gone_around_the_subject_and_inside_its_holes() {
        for (ground, ring) in [(GREEN, [240, 240, 245]), (GREEN, [20, 20, 22]), (MAGENTA, [40, 140, 50])] {
            let cut = opened(&cut_out(&ring_on(ground, ring), SQUARE, usize::MAX).unwrap());
            let (width, height) = cut.dimensions();
            assert!((159..=162).contains(&width) && width == height, "{width}x{height}: the subject fills its frame");
            assert_eq!(cut.get_pixel(1, 1)[3], 0, "the corner");
            assert_eq!(cut.get_pixel(width / 2, height / 2)[3], 0, "the hole");
            let Rgba([red, green, blue, alpha]) = *cut.get_pixel(20, height / 2);
            assert_eq!(([red, green, blue], alpha), (ring, 255));
        }
    }

    #[test]
    fn no_colour_of_the_ground_is_left_on_the_edge() {
        let cut = opened(&cut_out(&ring_on(GREEN, [240, 240, 245]), SQUARE, usize::MAX).unwrap());
        let green_edge = cut.pixels().filter(|pixel| pixel[3] > BARELY_SEEN && i16::from(pixel[1]) > i16::from(pixel[0].max(pixel[2])) + 12).count();
        assert_eq!(green_edge, 0);
        assert!(cut.pixels().any(|pixel| (40..215).contains(&pixel[3])), "the edge stays soft");
    }

    #[test]
    fn a_shadow_on_the_ground_stays_a_shadow() {
        let shadow = RgbImage::from_fn(200, 200, |x, y| match (x, y) {
            (60..140, 40..120) => Rgb([200, 200, 205]),
            (60..140, 120..140) => Rgb([0, 125, 10]),
            _ => Rgb(GREEN),
        });
        let cut = opened(&cut_out(&png(shadow), SQUARE, usize::MAX).unwrap());
        let Rgba([red, green, blue, alpha]) = *cut.get_pixel(cut.width() / 2, cut.height() - 8);
        assert!(red.max(green).max(blue) < 30 && (80..180).contains(&alpha), "{red} {green} {blue} {alpha}");
    }

    #[test]
    fn the_shaded_ground_behind_a_woven_seat_is_gone() {
        let cane = [200, 150, 90];
        let seat = RgbImage::from_fn(200, 200, |x, y| match (x, y) {
            (40..160, 40..160) => match ((x - 40) % 12, (y - 40) % 12) {
                (4..=8, 4..=8) => Rgb([20, 204, 56]),
                (3..=9, 3..=9) => Rgb([110, 177, 73]),
                _ => Rgb(cane),
            },
            _ => Rgb(GREEN),
        });
        let cut = opened(&cut_out(&png(seat), SQUARE, usize::MAX).unwrap());
        let green = cut.pixels().filter(|pixel| pixel[3] > BARELY_SEEN && i16::from(pixel[1]) > i16::from(pixel[0].max(pixel[2])) + 12).count();
        assert_eq!(green, 0);
        assert!(cut.get_pixel(6, 6)[3] < 110, "a hole lets the page through: {:?}", cut.get_pixel(6, 6));
        assert_eq!(*cut.get_pixel(0, 0), Rgba([200, 150, 90, 255]));
    }

    #[test]
    fn a_bright_spot_on_something_green_does_not_open_the_rest_of_it() {
        let leaf = RgbImage::from_fn(200, 200, |x, y| match (x, y) {
            (98..102, 98..102) => Rgb([40, 190, 50]),
            (60..140, 60..140) => Rgb([40, 120, 50]),
            (40..160, 40..160) => Rgb([240, 240, 240]),
            _ => Rgb(GREEN),
        });
        let cut = opened(&cut_out(&png(leaf), SQUARE, usize::MAX).unwrap());
        assert_eq!(*cut.get_pixel(30, 30), Rgba([40, 120, 50, 255]));
    }

    #[test]
    fn something_green_inside_the_subject_stays() {
        let shirt = RgbImage::from_fn(200, 200, |x, y| match (x, y) {
            (90..110, 90..110) => Rgb([40, 150, 60]),
            (40..160, 40..160) => Rgb([240, 240, 240]),
            _ => Rgb(GREEN),
        });
        let cut = opened(&cut_out(&png(shirt), SQUARE, usize::MAX).unwrap());
        assert_eq!(*cut.get_pixel(cut.width() / 2, cut.height() / 2), Rgba([40, 150, 60, 255]));
    }

    #[test]
    fn it_stands_at_the_foot_of_the_shape_that_was_asked_for() {
        let bar = png(RgbImage::from_fn(300, 300, |x, y| if (50..250).contains(&x) && (100..150).contains(&y) { Rgb([30, 30, 32]) } else { Rgb(GREEN) }));
        let cut = opened(&cut_out(&bar, (4, 3), usize::MAX).unwrap());
        assert_eq!(cut.dimensions(), (200, 150));
        assert_eq!((cut.get_pixel(100, 60)[3], cut.get_pixel(100, 149)[3]), (0, 255));
    }

    #[test]
    fn a_photo_with_a_ground_of_its_own_is_not_cut() {
        let street = RgbImage::from_fn(200, 200, |x, y| Rgb([(x % 200) as u8, 120, (y % 200) as u8]));
        assert!(cut_out(&png(street), SQUARE, usize::MAX).is_none());
        assert!(cut_out(&png(RgbImage::from_pixel(200, 200, Rgb(GREEN))), SQUARE, usize::MAX).is_none(), "nothing stands on it");
        assert!(cut_out(b"not a picture", SQUARE, usize::MAX).is_none());
    }

    #[test]
    fn a_heavy_one_gets_lighter() {
        let noisy = png(RgbImage::from_fn(1400, 1400, |x, y| if (200..1200).contains(&x) && (200..1200).contains(&y) { Rgb([(x * 7 % 251) as u8, (x * y % 90) as u8, (y * 13 % 241) as u8]) } else { Rgb(GREEN) }));
        let free = cut_out(&noisy, SQUARE, usize::MAX).unwrap();
        let light = cut_out(&noisy, SQUARE, free.len() / 3).unwrap();
        assert!(light.len() <= free.len() / 3, "{} of {}", light.len(), free.len());
    }

    #[test]
    fn it_is_shown_on_plain_grey_to_whoever_cannot_see_through() {
        let cut = cut_out(&ring_on(GREEN, [20, 20, 22]), SQUARE, usize::MAX).unwrap();
        let flat = image::load_from_memory(&shown_on_grey(&cut).unwrap()).unwrap().to_rgb8();
        assert!(flat.get_pixel(1, 1).0.iter().all(|part| (220..=230).contains(part)), "{:?}", flat.get_pixel(1, 1));
    }
}
