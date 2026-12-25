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

fn list_dotfile_fixture(options: &[&str]) -> String {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_eza"))
        .args([
            "--oneline",
            "--color=never",
            "--icons=never",
            "--sort=extension",
        ])
        .args(options)
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/itest-dotfiles"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn group_dotfiles_keeps_directory_grouping_primary() {
    let output = list_dotfile_fixture(&["--all", "--group-directories-first", "--group-dotfiles"]);
    assert_eq!(
        output.lines().collect::<Vec<_>>(),
        [
            ".hidden-dir.zz",
            "visible-dir.aa",
            ".dot-a.aa",
            ".dot-z.zz",
            "a.aa",
            "z.zz"
        ]
    );
}

#[test]
fn group_dotfiles_keeps_reversed_sort_within_each_group() {
    let output = list_dotfile_fixture(&[
        "--all",
        "--reverse",
        "--group-directories-last",
        "--group-dotfiles",
    ]);
    assert_eq!(
        output.lines().collect::<Vec<_>>(),
        [
            ".dot-z.zz",
            ".dot-a.aa",
            "z.zz",
            "a.aa",
            ".hidden-dir.zz",
            "visible-dir.aa"
        ]
    );
}

#[test]
fn group_dotfiles_does_not_show_hidden_entries_by_itself() {
    assert_eq!(
        list_dotfile_fixture(&["--group-dotfiles"]),
        list_dotfile_fixture(&[])
    );
}

#[test]
fn group_dotfiles_reverses_equal_sort_keys_within_each_group() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_eza"))
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/itest-dotfiles"))
        .args([
            "--oneline",
            "--color=never",
            "--icons=never",
            "--sort=size",
            "--reverse",
            "--group-dotfiles",
            ".dot-z.zz",
            "z.zz",
            ".dot-a.aa",
            "a.aa",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [".dot-a.aa", ".dot-z.zz", "a.aa", "z.zz"]
    );
}
