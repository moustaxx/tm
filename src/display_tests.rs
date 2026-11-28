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
