use project_x_protocol::{API_VERSION, WorldStatus};

/// Reject incompatible or invalid snapshots before rendering.
pub fn clock_parts(status: &WorldStatus) -> Option<(u32, u32)> {
    if status.api_version != API_VERSION || status.second_of_day >= 86_400 {
        return None;
    }
    Some((status.second_of_day / 3600, status.second_of_day / 60 % 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_clock() {
        let mut status = WorldStatus {
            api_version: API_VERSION,
            version: "test".into(),
            day: 1,
            second_of_day: 45_000,
        };
        assert_eq!(clock_parts(&status), Some((12, 30)));
        status.second_of_day = 86_400;
        assert_eq!(clock_parts(&status), None);
        status.second_of_day = 0;
        status.api_version = 0;
        assert_eq!(clock_parts(&status), None);
    }
}
