pub fn format_rate(bytes_per_second: f64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    if bytes_per_second < 0.0 {
        return "--".to_string();
    }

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
