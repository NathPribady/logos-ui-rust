//! Small numeric helpers shared by the charts.

/// Round tick values covering `min..=max`: 0, 50, 100, 150…
pub fn nice_ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() {
        return vec![0.0];
    }
    let max = if min == max { min + 1.0 } else { max };
    let raw = (max - min) / count.max(1) as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = (if norm >= 5.0 {
        10.0
    } else if norm >= 2.5 {
        5.0
    } else if norm >= 1.5 {
        2.0
    } else {
        1.0
    }) * mag;
    let start = (min / step).floor() * step;
    let mut ticks = Vec::new();
    let mut v = start;
    while v <= max + step * 0.5 {
        ticks.push((v / step).round() * step);
        v += step;
    }
    if let Some(&last) = ticks.last() {
        if last < max {
            ticks.push(last + step);
        }
    }
    ticks
}

/// Maps a value from one range to another.
pub fn scale_linear(d0: f64, d1: f64, r0: f64, r1: f64) -> impl Fn(f64) -> f64 + Copy {
    move |v| {
        if d1 == d0 {
            r0
        } else {
            r0 + (v - d0) / (d1 - d0) * (r1 - r0)
        }
    }
}

/// Keeps a number within two bounds.
pub fn clamp(n: f64, min: f64, max: f64) -> f64 {
    n.max(min).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks() {
        assert_eq!(nice_ticks(0.0, 180.0, 4), vec![0.0, 50.0, 100.0, 150.0, 200.0]);
        assert_eq!(nice_ticks(0.0, 1.0, 4), vec![0.0, 0.5, 1.0]);
        assert_eq!(nice_ticks(5.0, 5.0, 4), vec![5.0, 5.5, 6.0]);
        assert_eq!(nice_ticks(0.0, 7.0, 4), vec![0.0, 2.0, 4.0, 6.0, 8.0]);
        assert_eq!(nice_ticks(-3.0, 12.0, 4), vec![-5.0, 0.0, 5.0, 10.0, 15.0]);
        assert_eq!(nice_ticks(f64::NAN, 1.0, 4), vec![0.0]);
    }

    #[test]
    fn linear() {
        let s = scale_linear(0.0, 10.0, 100.0, 200.0);
        assert_eq!(s(5.0), 150.0);
        assert_eq!(scale_linear(1.0, 1.0, 3.0, 9.0)(7.0), 3.0);
    }
}
