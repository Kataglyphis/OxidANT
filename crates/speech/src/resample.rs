//! Resampling with a Hann-windowed sinc low-pass, so downsampling does not fold high tones back in.

/// The rate Whisper reads.
pub const WHISPER_SAMPLE_RATE: u32 = 16_000;

/// Zero crossings on each side of the kernel's centre, at the lower of the two rates.
const HALF_LOBES: f64 = 16.0;

/// Resamples `input` from `from_hz` to `to_hz`; equal rates return a copy.
pub fn resample(input: &[f32], from_hz: u32, to_hz: u32) -> Vec<f32> {
    if from_hz == to_hz || input.is_empty() {
        return input.to_vec();
    }
    let (from, to) = (f64::from(from_hz), f64::from(to_hz));
    let step = from / to;
    let cutoff = (to / from).min(1.0);
    let half = HALF_LOBES / cutoff;
    let out_len = (input.len() as f64 * to / from).ceil() as usize;
    (0..out_len)
        .map(|j| filtered_at(input, j as f64 * step, cutoff, half))
        .collect()
}

/// One output sample: the input around `centre`, low-passed to `cutoff` of its Nyquist rate.
fn filtered_at(input: &[f32], centre: f64, cutoff: f64, half: f64) -> f32 {
    let lo = (centre - half).ceil().max(0.0) as usize;
    let hi = ((centre + half).floor().max(0.0) as usize).min(input.len() - 1);
    let (mut sum, mut weight) = (0.0_f64, 0.0_f64);
    for (k, &x) in input.iter().enumerate().take(hi + 1).skip(lo) {
        let distance = centre - k as f64;
        let tap = cutoff * sinc(cutoff * distance) * hann(distance / half);
        sum += f64::from(x) * tap;
        weight += tap;
    }
    // Normalising by the taps used keeps a constant level exact at the edges too.
    if weight > 0.0 {
        (sum / weight) as f32
    } else {
        0.0
    }
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-12 {
        return 1.0;
    }
    let px = std::f64::consts::PI * x;
    px.sin() / px
}

fn hann(u: f64) -> f64 {
    if u.abs() >= 1.0 {
        return 0.0;
    }
    0.5 * (1.0 + (std::f64::consts::PI * u).cos())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, hz: f64, seconds: f64, amplitude: f32) -> Vec<f32> {
        let n = (f64::from(rate) * seconds) as usize;
        (0..n)
            .map(|i| {
                let phase = 2.0 * std::f64::consts::PI * hz * i as f64 / f64::from(rate);
                amplitude * phase.sin() as f32
            })
            .collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0_f32, |max, s| max.max(s.abs()))
    }

    #[test]
    fn equal_rates_return_the_input() {
        let input = tone(16_000, 440.0, 0.1, 0.5);
        assert_eq!(resample(&input, 16_000, 16_000), input);
    }

    #[test]
    fn output_length_follows_the_rate_ratio() {
        assert_eq!(resample(&[0.0; 48_000], 48_000, 16_000).len(), 16_000);
        assert_eq!(resample(&[0.0; 44_100], 44_100, 16_000).len(), 16_000);
        assert_eq!(resample(&[0.0; 8_000], 8_000, 16_000).len(), 16_000);
    }

    #[test]
    fn a_constant_level_stays_exact() {
        let out = resample(&[0.5; 4_800], 48_000, 16_000);
        assert!(out.iter().all(|s| (s - 0.5).abs() < 1e-6));
    }

    #[test]
    fn an_in_band_tone_keeps_its_amplitude() {
        let out = resample(&tone(48_000, 1_000.0, 0.5, 0.5), 48_000, 16_000);
        let middle = &out[200..out.len() - 200];
        assert!((peak(middle) - 0.5).abs() < 0.01, "peak {}", peak(middle));
    }

    #[test]
    fn a_tone_above_the_new_nyquist_is_removed() {
        let out = resample(&tone(48_000, 12_000.0, 0.5, 0.5), 48_000, 16_000);
        let middle = &out[200..out.len() - 200];
        assert!(peak(middle) < 0.01, "peak {}", peak(middle));
    }

    #[test]
    fn upsampling_keeps_an_in_band_tone() {
        let out = resample(&tone(8_000, 1_000.0, 0.5, 0.5), 8_000, 16_000);
        let middle = &out[100..out.len() - 100];
        assert!((peak(middle) - 0.5).abs() < 0.01, "peak {}", peak(middle));
    }
}
