//! The mel filter bank of Whisper's front end: Slaney-scaled triangles, as librosa builds them.

/// Hz to mel on the Slaney scale: linear below 1 kHz, logarithmic above.
fn hz_to_mel(hz: f64) -> f64 {
    const F_SP: f64 = 200.0 / 3.0;
    const MIN_LOG_HZ: f64 = 1000.0;
    let min_log_mel = MIN_LOG_HZ / F_SP;
    let log_step = 6.4_f64.ln() / 27.0;
    if hz >= MIN_LOG_HZ {
        min_log_mel + (hz / MIN_LOG_HZ).ln() / log_step
    } else {
        hz / F_SP
    }
}

/// The inverse of `hz_to_mel`.
fn mel_to_hz(mel: f64) -> f64 {
    const F_SP: f64 = 200.0 / 3.0;
    const MIN_LOG_HZ: f64 = 1000.0;
    let min_log_mel = MIN_LOG_HZ / F_SP;
    let log_step = 6.4_f64.ln() / 27.0;
    if mel >= min_log_mel {
        MIN_LOG_HZ * (log_step * (mel - min_log_mel)).exp()
    } else {
        F_SP * mel
    }
}

/// `n_mels` rows of `n_fft / 2 + 1` weights, row-major: librosa's `mel(htk=False, norm="slaney")`.
pub fn mel_filters(n_mels: usize, n_fft: usize, sample_rate: usize) -> Vec<f32> {
    let bins = n_fft / 2 + 1;
    let rate = sample_rate as f64;
    let (mel_min, mel_max) = (hz_to_mel(0.0), hz_to_mel(rate / 2.0));
    let points: Vec<f64> = (0..n_mels + 2)
        .map(|i| mel_to_hz(mel_min + (mel_max - mel_min) * i as f64 / (n_mels + 1) as f64))
        .collect();
    let mut weights = vec![0.0_f32; n_mels * bins];
    for (m, row) in weights.chunks_mut(bins).enumerate() {
        let norm = 2.0 / (points[m + 2] - points[m]);
        for (k, weight) in row.iter_mut().enumerate() {
            let freq = k as f64 * rate / n_fft as f64;
            let rising = (freq - points[m]) / (points[m + 1] - points[m]);
            let falling = (points[m + 2] - freq) / (points[m + 2] - points[m + 1]);
            *weight = (rising.min(falling).max(0.0) * norm) as f32;
        }
    }
    weights
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slaney_scale_is_linear_below_1khz_and_logarithmic_above() {
        assert!((hz_to_mel(300.0) - 4.5).abs() < 1e-9);
        assert!((hz_to_mel(1000.0) - 15.0).abs() < 1e-9);
        for hz in [0.0, 150.0, 999.0, 1000.0, 4000.0, 8000.0] {
            assert!((mel_to_hz(hz_to_mel(hz)) - hz).abs() < 1e-6, "{hz} Hz");
        }
    }

    #[test]
    fn each_band_is_a_non_negative_triangle_and_the_bands_move_up() {
        let (n_mels, n_fft) = (80, 400);
        let bins = n_fft / 2 + 1;
        let weights = mel_filters(n_mels, n_fft, 16_000);
        assert_eq!(weights.len(), n_mels * bins);
        let mut previous_peak = 0;
        for row in weights.chunks(bins) {
            assert!(row.iter().all(|w| w.is_finite() && *w >= 0.0));
            let peak = row
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map_or(0, |(k, _)| k);
            assert!(row[..=peak].windows(2).all(|p| p[0] <= p[1] + 1e-7));
            assert!(row[peak..].windows(2).all(|p| p[0] + 1e-7 >= p[1]));
            assert!(peak >= previous_peak);
            previous_peak = peak;
        }
    }
}
