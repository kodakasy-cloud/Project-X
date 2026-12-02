/// Clock anchored to Unix time; one real hour equals one game day.
pub const REAL_SECONDS_PER_DAY: u64 = 3600;
pub const GAME_SECONDS_PER_DAY: u64 = 86400;
#[derive(Debug, PartialEq, Eq)]
pub struct WorldTime {
    pub day: u64,
    pub second_of_day: u32,
}
pub fn world_time(unix_seconds: u64) -> WorldTime {
    WorldTime {
        day: unix_seconds / REAL_SECONDS_PER_DAY,
        second_of_day: ((unix_seconds % REAL_SECONDS_PER_DAY) * 24) as u32,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quarter_day() {
        assert_eq!(world_time(900).second_of_day, 21600);
    }
    #[test]
    fn day_rollover() {
        assert_eq!(
            world_time(3600),
            WorldTime {
                day: 1,
                second_of_day: 0
            }
        );
    }
    #[test]
    fn maximum_timestamp() {
        assert!(u64::from(world_time(u64::MAX).second_of_day) < GAME_SECONDS_PER_DAY);
    }
}
