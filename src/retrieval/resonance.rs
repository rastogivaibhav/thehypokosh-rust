use std::collections::BTreeMap;

use crate::model::ResonanceProfile;

/// v0.1 intentionally avoids cosine similarity. This is a cheap, deterministic
/// banded resonance profile. Replace with DCT/FFT later without changing APIs.
pub fn resonance_profile(text: &str) -> ResonanceProfile {
    let mut low = 0.0;
    let mut mid = 0.0;
    let mut high = 0.0;
    for token in text.split_whitespace() {
        let len = token.chars().count() as f64;
        match len as usize {
            0..=4 => low += 1.0,
            5..=8 => mid += 1.0,
            _ => high += 1.0,
        }
    }
    let total = low + mid + high;
    let norm = |x: f64| if total > 0.0 { x / total } else { 0.0 };
    let mut bands = BTreeMap::new();
    bands.insert("low".into(), norm(low));
    bands.insert("mid".into(), norm(mid));
    bands.insert("high".into(), norm(high));
    ResonanceProfile { bands }
}

pub fn resonance_strength(a: &ResonanceProfile, b: &ResonanceProfile) -> f64 {
    ["low", "mid", "high"]
        .iter()
        .map(|k| a.bands.get(*k).unwrap_or(&0.0) * b.bands.get(*k).unwrap_or(&0.0))
        .sum()
}
