use nostr_types::Unixtime;
use time::UtcOffset;

/// The offset of the local timezone, or UTC when it cannot be determined.
pub fn local_offset() -> UtcOffset {
    UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC)
}

/// Show a unix timestamp as a date and time in the local timezone,
/// like `5 Dec 2026 14:03:09`.
///
/// A timestamp outside the supported range is shown as the unix epoch.
pub fn unixtime_to_string(timestamp: i64) -> String {
    format_in(timestamp, local_offset())
}

fn format_in(timestamp: i64, offset: UtcOffset) -> String {
    const FORMAT: &[time::format_description::FormatItem<'static>] = time::macros::format_description!(
        "[day padding:none] [month repr:short] [year] [hour]:[minute]:[second]"
    );

    let stamp = time::OffsetDateTime::from_unix_timestamp(timestamp)
        .unwrap_or(time::OffsetDateTime::UNIX_EPOCH);

    stamp.to_offset(offset).format(FORMAT).unwrap_or_default()
}

pub fn date_ago(then: Unixtime) -> String {
    let now = Unixtime::now();
    let seconds = now.0 - then.0;
    let minutes: f32 = seconds as f32 / 60.0;
    let hours: f32 = minutes / 60.0;
    let days: f32 = hours / 24.0;
    let years: f32 = days / 365.0;

    if seconds < 45 {
        format!("{}s", seconds)
    } else if seconds < 90 {
        "1m".to_string()
    } else if minutes < 45.0 {
        format!("{}m", minutes as i64)
    } else if minutes < 90.0 {
        "1h".to_string()
    } else if hours < 24.0 {
        format!("{}h", hours as i64)
    } else if hours < 42.0 {
        "1d".to_string()
    } else if days < 14.0 {
        format!("{}d", days as i64)
    } else if days < 56.0 {
        format!("{}w", (days / 7.0) as i64)
    } else if days < 365.0 {
        format!("{}M", (days / 30.0) as i64)
    } else if years < 1.5 {
        "1y".to_string()
    } else {
        format!("{}y", years as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::UtcOffset;

    #[test]
    fn test_format_in() {
        let utc = UtcOffset::UTC;
        assert_eq!(format_in(0, utc), "1 Jan 1970 00:00:00");
        assert_eq!(format_in(1_767_225_389, utc), "31 Dec 2025 23:56:29");

        // The same instant, one hour to the east
        let plus_one = UtcOffset::from_hms(1, 0, 0).unwrap();
        assert_eq!(format_in(1_767_225_389, plus_one), "1 Jan 2026 00:56:29");

        // Out of range timestamps are shown as the unix epoch
        assert_eq!(format_in(i64::MAX, utc), "1 Jan 1970 00:00:00");
    }
}
