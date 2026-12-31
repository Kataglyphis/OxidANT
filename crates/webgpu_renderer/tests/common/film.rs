//! A thin film's colours summed wavelength by wavelength, which `thin_film.slang` takes from a fit.

use std::f64::consts::PI;

/// CIE XYZ of a white light as linear Rec. 709.
const TO_RGB: [[f64; 3]; 3] = [
    [2.689655, -1.275862, -0.413793],
    [-1.022108, 1.978287, 0.043821],
    [0.061224, -0.224490, 1.163266],
];

/// One side of a CIE curve is a Gaussian of `below`, the other of `above` (Wyman, Sloan and Shirley 2013).
fn hump(nanometres: f64, centre: f64, below: f64, above: f64) -> f64 {
    let off = nanometres - centre;
    (-0.5 * (off * if off < 0.0 { below } else { above }).powi(2)).exp()
}

/// The CIE 1931 curves at a wavelength.
fn seen(nanometres: f64) -> [f64; 3] {
    let at = |centre, below, above| hump(nanometres, centre, below, above);
    [
        1.056 * at(599.8, 0.0264, 0.0323) + 0.362 * at(442.0, 0.0624, 0.0374)
            - 0.065 * at(501.1, 0.0490, 0.0382),
        0.821 * at(568.8, 0.0213, 0.0247) + 0.286 * at(530.9, 0.0613, 0.0322),
        1.217 * at(437.0, 0.0845, 0.0278) + 0.681 * at(459.0, 0.0385, 0.0725),
    ]
}

fn schlick(cosine: f64, facing: f64) -> f64 {
    facing + (1.0 - facing) * (1.0 - cosine).powi(5)
}

/// What a film of index `ior` over a base of reflectance `base` mirrors of one wavelength: all the echoes inside it, by Airy.
fn mirrored(base: f64, ior: f64, phase: f64, (outside, inside): (f64, f64)) -> f64 {
    let front = schlick(outside, ((ior - 1.0) / (ior + 1.0)).powi(2)).sqrt();
    let below = (1.0 + base.sqrt()) / (1.0 - base.sqrt());
    let step = (ior - below) / (ior + below);
    let back = schlick(inside, step * step).sqrt() * step.signum();
    // The front face turns its wave by half a length, the back one where the base is denser than the film.
    let (cos, both) = (phase.cos(), -front * back);
    (front * front + back * back + 2.0 * both * cos) / (1.0 + both * both + 2.0 * both * cos)
}

/// The film's share of white light at a cosine of `mu`, over a base of one reflectance for each colour.
fn mirrors(base: [f64; 3], ior: f64, nanometres: f64, mu: f64) -> [f64; 3] {
    let inside = (1.0 - (1.0 - mu * mu) / (ior * ior)).sqrt();
    std::array::from_fn(|channel| {
        let (mut sum, mut whole) = ([0.0; 3], [0.0; 3]);
        for wavelength in 360..=830 {
            let wavelength = f64::from(wavelength);
            let phase = 4.0 * PI * ior * nanometres * inside / wavelength;
            let share = mirrored(base[channel], ior, phase, (mu, inside));
            for (curve, seen) in seen(wavelength).into_iter().enumerate() {
                sum[curve] += seen * share;
                whole[curve] += seen;
            }
        }
        let xyz = [0, 1, 2].map(|curve| sum[curve] / whole[curve]);
        let row = TO_RGB[channel];
        let colour = row.iter().zip(xyz).map(|(to, from)| to * from).sum::<f64>();
        colour.clamp(0.0, 1.0)
    })
}

/// The reflectance head on whose Schlick curve goes through what the film mirrors at `mu`.
pub fn facing(base: [f64; 3], (ior, nanometres): (f64, f64), mu: f64) -> [f64; 3] {
    let grazing = (1.0 - mu).powi(5);
    mirrors(base, ior, nanometres, mu)
        .map(|share| ((share - grazing) / (1.0 - grazing)).clamp(0.0, 1.0))
}
