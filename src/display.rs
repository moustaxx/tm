#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpeedUnit {
    Auto,
    Kilobyte,
    Kilobit,
    Kibibyte,
    Kibibit,
    Megabyte,
    Mebibyte,
}

impl SpeedUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Kilobyte => "kB",
            Self::Kilobit => "kb",
            Self::Kibibyte => "KiB",
            Self::Kibibit => "Kib",
            Self::Megabyte => "MB",
            Self::Mebibyte => "MiB",
        }
    }

    pub fn config_value(self) -> &'static str {
        self.label()
    }

    pub fn from_config_value(value: &str) -> Option<Self> {
        match value {
            "Auto" => Some(Self::Auto),
            "kB" => Some(Self::Kilobyte),
            "kb" => Some(Self::Kilobit),
            "KiB" => Some(Self::Kibibyte),
            "Kib" => Some(Self::Kibibit),
            "MB" => Some(Self::Megabyte),
            "MiB" => Some(Self::Mebibyte),
            _ => None,
        }
    }
}

pub fn format_rate(bytes_per_second: f64) -> String {
    format_rate_with_unit(bytes_per_second, SpeedUnit::Auto)
}

pub fn format_rate_with_unit(bytes_per_second: f64, unit: SpeedUnit) -> String {
    if bytes_per_second < 0.0 {
        return "--".to_string();
    }

    let (divisor, suffix) = match unit {
        SpeedUnit::Auto => return format_rate_auto(bytes_per_second),
        SpeedUnit::Kilobyte => (1_000.0, "kB"),
        SpeedUnit::Kilobit => (1_000.0 / 8.0, "kb"),
        SpeedUnit::Kibibyte => (1_024.0, "KiB"),
        SpeedUnit::Kibibit => (1_024.0 / 8.0, "Kib"),
        SpeedUnit::Megabyte => (1_000_000.0, "MB"),
        SpeedUnit::Mebibyte => (1_048_576.0, "MiB"),
    };

    format!("{:.1} {suffix}/s", bytes_per_second / divisor)
}

fn format_rate_auto(bytes_per_second: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    if bytes_per_second >= GB {
        return format!("{:.1} GB/s", bytes_per_second / GB);
    }
    if bytes_per_second >= MB {
        return format!("{:.1} MB/s", bytes_per_second / MB);
    }
    if bytes_per_second >= KB {
        return format!("{:.1} KB/s", bytes_per_second / KB);
    }
    format!("{:.0} B/s", bytes_per_second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_unit_labels_round_trip_through_config_values() {
        let units = [
            (SpeedUnit::Auto, "Auto"),
            (SpeedUnit::Kilobyte, "kB"),
            (SpeedUnit::Kilobit, "kb"),
            (SpeedUnit::Kibibyte, "KiB"),
            (SpeedUnit::Kibibit, "Kib"),
            (SpeedUnit::Megabyte, "MB"),
            (SpeedUnit::Mebibyte, "MiB"),
        ];

        for (unit, label) in units {
            assert_eq!(unit.label(), label);
            assert_eq!(unit.config_value(), label);
            assert_eq!(SpeedUnit::from_config_value(label), Some(unit));
        }
        assert_eq!(SpeedUnit::from_config_value("unknown"), None);
    }

    #[test]
    fn auto_unit_retains_existing_formatting() {
        assert_eq!(format_rate_with_unit(0.0, SpeedUnit::Auto), "0 B/s");
        assert_eq!(format_rate_with_unit(1536.0, SpeedUnit::Auto), "1.5 KB/s");
        assert_eq!(
            format_rate_with_unit(1_572_864.0, SpeedUnit::Auto),
            "1.5 MB/s"
        );
    }

    #[test]
    fn formats_fixed_byte_and_bit_units() {
        assert_eq!(
            format_rate_with_unit(1536.0, SpeedUnit::Kilobyte),
            "1.5 kB/s"
        );
        assert_eq!(
            format_rate_with_unit(1536.0, SpeedUnit::Kilobit),
            "12.3 kb/s"
        );
        assert_eq!(
            format_rate_with_unit(1536.0, SpeedUnit::Kibibyte),
            "1.5 KiB/s"
        );
        assert_eq!(
            format_rate_with_unit(1536.0, SpeedUnit::Kibibit),
            "12.0 Kib/s"
        );
        assert_eq!(
            format_rate_with_unit(1_000_000.0, SpeedUnit::Megabyte),
            "1.0 MB/s"
        );
        assert_eq!(
            format_rate_with_unit(1_048_576.0, SpeedUnit::Mebibyte),
            "1.0 MiB/s"
        );
    }

    #[test]
    fn fixed_units_reject_negative_rates() {
        for unit in [
            SpeedUnit::Kilobyte,
            SpeedUnit::Kilobit,
            SpeedUnit::Kibibyte,
            SpeedUnit::Kibibit,
            SpeedUnit::Megabyte,
            SpeedUnit::Mebibyte,
        ] {
            assert_eq!(format_rate_with_unit(-1.0, unit), "--");
        }
    }

    #[test]
    fn formats_zero_bytes_per_second() {
        assert_eq!(format_rate(0.0), "0 B/s");
    }

    #[test]
    fn formats_kibibytes_per_second() {
        assert_eq!(format_rate(1536.0), "1.5 KB/s");
    }

    #[test]
    fn formats_mebibytes_per_second() {
        assert_eq!(format_rate(1_572_864.0), "1.5 MB/s");
    }
}
