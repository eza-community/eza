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

#[cfg(feature = "git")]
mod regression_tests {
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    pub fn temp_dir(name: &str) -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("eza-cli-test-{name}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    pub fn eza() -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_eza"));
        command
            .env_remove("EZA_COLORS")
            .env_remove("EXA_COLORS")
            .env_remove("LS_COLORS")
            .env_remove("EZA_CONFIG_DIR")
            .env("LC_ALL", "C");
        command
    }

    #[test]
    fn git_repos_does_not_show_dot_git_metadata_directory() {
        let dir = temp_dir("git-repos-dotgit");
        git2::Repository::init(&dir).unwrap();
        std::fs::write(dir.join("file.txt"), "").unwrap();

        let output = eza()
            .current_dir(&dir)
            .args([
                "-a",
                "-l",
                "--git-repos",
                "--no-user",
                "--no-time",
                "--no-permissions",
                "--header",
                ".",
            ])
            .output()
            .unwrap();

        assert!(
            output.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            !stdout.contains("Git Repo"),
            "unexpected Git Repo column for .git metadata:\n{stdout}"
        );
        assert!(
            stdout.contains(".git"),
            "listing should still show .git:\n{stdout}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
