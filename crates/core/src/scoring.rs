//! Puan hesabı.

use std::time::Duration;

/// Başaktaki tane sayısı. Her tane günlük hedefin onda biridir.
pub const GRAINS: u32 = 10;

/// Tamamlanan her odak dakikası `per_minute` puandır; yarım dakika sayılmaz.
pub fn points(worked: Duration, per_minute: f64) -> i32 {
    let minutes = (worked.as_secs() / 60) as f64;
    (minutes * per_minute).floor() as i32
}

/// Günlük hedefe göre dolu tane sayısı.
pub fn full_grains(points: i32, goal: i32) -> u32 {
    if goal <= 0 {
        return GRAINS;
    }
    let grains = i64::from(points.max(0)) * i64::from(GRAINS) / i64::from(goal);
    grains.min(i64::from(GRAINS)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bir_dakika_bir_puan() {
        assert_eq!(points(Duration::from_secs(25 * 60), 1.0), 25);
        assert_eq!(points(Duration::from_secs(7 * 60 + 59), 1.0), 7);
        assert_eq!(points(Duration::from_secs(10 * 60), 1.5), 15);
    }

    #[test]
    fn basak_hedefle_dolar() {
        assert_eq!(full_grains(0, 100), 0);
        assert_eq!(full_grains(69, 100), 6);
        assert_eq!(full_grains(100, 100), 10);
        assert_eq!(full_grains(250, 100), 10);
    }
}
