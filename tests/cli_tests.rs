#[test]
fn cli_all_tests() {
    trycmd::TestCases::new().case("tests/cmd/*_all.toml");
}

#[test]
#[cfg(unix)]
fn cli_unix_tests() {
    trycmd::TestCases::new().case("tests/cmd/*_unix.toml");
}

#[test]
#[cfg(windows)]
fn cli_windows_tests() {
    trycmd::TestCases::new().case("tests/cmd/*_windows.toml");
}

#[test]
#[cfg(feature = "nix-local")]
fn cli_nix_local_tests() {
    trycmd::TestCases::new().case("tests/cmd/*_nix_local.toml");
}

#[test]
#[cfg(feature = "powertest")]
fn cli_powertest_tests() {
    trycmd::TestCases::new().case("tests/ptests/*.toml");
}

#[test]
#[cfg(feature = "nix")]
fn cli_nix_generated_tests() {
    trycmd::TestCases::new().case("tests/gen/*.toml");
}

#[test]
#[cfg(unix)]
fn timezone_uses_offset_at_timestamp() {
    use std::fs::{self, File, FileTimes};
    use std::process::Command;
    use std::time::{Duration, SystemTime};

    let dir = std::env::temp_dir().join(format!("eza-tz-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    // 2014-01-15 11:00 UTC is 12:00 in CET (winter, UTC+1).
    // 2014-07-15 10:00 UTC is 12:00 in CEST (summer, UTC+2).
    // Use a POSIX TZ rule so the test does not need system tzdata (Nix sandbox).
    let cases = [
        ("winter", 1_389_783_600_u64, "2014-01-15 12:00"),
        ("summer", 1_405_418_400_u64, "2014-07-15 12:00"),
    ];
    for (name, secs, _) in cases {
        let path = dir.join(name);
        let file = File::create(&path).unwrap();
        let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
        file.set_times(FileTimes::new().set_modified(mtime))
            .unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_eza"))
        .current_dir(&dir)
        .args([
            "--color=never",
            "--long",
            "--time-style=long-iso",
            "--no-permissions",
            "--no-filesize",
            "--no-user",
            "winter",
            "summer",
        ])
        .env("TZ", "CET-1CEST,M3.5.0,M10.5.0/3")
        .env_remove("EZA_TIME_STYLE")
        .env_remove("EXA_TIME_STYLE")
        .env_remove("EZA_COLORS")
        .env_remove("EXA_COLORS")
        .env_remove("LS_COLORS")
        .output()
        .unwrap();

    let _ = fs::remove_dir_all(&dir);

    assert!(output.status.success(), "eza failed: {output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    for (name, _, expected) in cases {
        let line = stdout
            .lines()
            .find(|line| line.ends_with(name))
            .unwrap_or_else(|| panic!("missing line for {name} in: {stdout}"));
        assert!(
            line.contains(expected),
            "{name}: expected {expected:?} in {line:?}"
        );
    }
}
