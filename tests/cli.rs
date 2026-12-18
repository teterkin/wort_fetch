use std::process::{Command, Output};

fn run(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_wort_fetch"));
    command.args(args);
    command.env_remove("NO_COLOR");
    command.env_remove("WORT_NO_EMOJI");
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().expect("run wort_fetch")
}

#[cfg(target_os = "macos")]
#[test]
fn piped_output_is_plain_and_contains_all_metrics() {
    let output = run(&[], &[]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains('\x1b'), "stdout: {stdout}");
    assert!(!stderr.contains('\x1b'), "stderr: {stderr}");
    assert!(stdout.contains("OS:"));
    assert!(stdout.contains("Host:"));
    assert!(stdout.contains("Kernel:"));
    assert!(stdout.contains("Uptime:"));
    assert!(stdout.contains("Shell:"));
    assert!(stdout.contains("Chip:"));
    assert!(stdout.contains("GPU:"));
    assert!(stdout.contains("Display:"));
    assert!(stdout.contains("Memory:"));
    assert!(stdout.contains("Tip:"));
    assert!(stdout.contains("--help"));
    assert!(stdout.contains("--demo"));
    assert!(!stdout.contains("Probing system"));
    assert!(!stdout.contains("Building panel"));
}

#[cfg(target_os = "macos")]
#[test]
fn normal_output_has_tip_and_no_building_steps() {
    let output = run(&[], &[]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.contains("Tip:"), "stdout: {stdout}");
    assert!(stdout.contains("--help"), "stdout: {stdout}");
    assert!(stdout.contains("--demo"), "stdout: {stdout}");
    assert!(!stdout.contains("Probing system"), "stdout: {stdout}");
    assert!(!stderr.contains("Probing system"), "stderr: {stderr}");
    assert!(!stdout.contains("Building panel"), "stdout: {stdout}");
    assert!(!stderr.contains("Building panel"), "stderr: {stderr}");
    assert!(
        stdout.contains("==> Collecting system information"),
        "stdout: {stdout}"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn no_color_flag_output_is_plain() {
    let output = run(&["--no-color"], &[]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains('\x1b'), "stdout: {stdout}");
    assert!(!stderr.contains('\x1b'), "stderr: {stderr}");
}

#[cfg(target_os = "macos")]
#[test]
fn no_color_env_output_is_plain() {
    let output = run(&[], &[("NO_COLOR", "1")]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains('\x1b'), "stdout: {stdout}");
    assert!(!stderr.contains('\x1b'), "stderr: {stderr}");
}

#[cfg(target_os = "macos")]
#[test]
fn missing_shell_prints_warning_to_stderr() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_wort_fetch"));
    command.env_remove("NO_COLOR");
    command.env_remove("SHELL");
    let output = command.output().expect("run wort_fetch");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Warning:"), "stderr: {stderr}");
    assert!(stderr.contains("SHELL"), "stderr: {stderr}");
    assert!(stdout.contains("Shell: unknown"), "stdout: {stdout}");
}

#[cfg(target_os = "macos")]
#[test]
fn demo_shows_word_capabilities_without_ansi() {
    let output = run(&["--demo"], &[]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains('\x1b'), "stdout: {stdout}");
    assert!(!stderr.contains('\x1b'), "stderr: {stderr}");
    assert!(stdout.contains("==> Bold text display"), "stdout: {stdout}");
    assert!(stdout.contains("==> Palette display"), "stdout: {stdout}");
    assert!(stdout.contains("==> Statuses display"), "stdout: {stdout}");
    assert!(stdout.contains("==> Spinner display"), "stdout: {stdout}");
    assert!(stdout.contains("==> Menu display"), "stdout: {stdout}");
    assert!(!stdout.contains("==> wort demo"), "stdout: {stdout}");
    let order = [
        "==> Bold text display",
        "==> Palette display",
        "==> Statuses display",
        "==> Downloading bottle manifests",
        "==> Fetching downloads for: wort-demo",
        "==> Pouring wort-demo",
        "==> Spinner display",
        "==> Caveats",
        "==> Menu display",
    ];
    let mut last = 0;
    for heading in order {
        let position = stdout
            .find(heading)
            .unwrap_or_else(|| panic!("missing {heading}: {stdout}"));
        assert!(position >= last, "out of order: {heading} in {stdout}");
        last = position;
    }
    assert!(stdout.contains("Bold text"), "stdout: {stdout}");
    assert!(stdout.contains("Palette"), "stdout: {stdout}");
    assert!(stdout.contains("magenta"), "stdout: {stdout}");
    assert!(stdout.contains("✔︎"), "stdout: {stdout}");
    assert!(
        stdout.contains("Bottle Manifest wort-demo (0.1.0)"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("Verified"), "stdout: {stdout}");
    assert!(stdout.contains("Downloaded"), "stdout: {stdout}");
    assert!(stdout.contains("🍺"), "stdout: {stdout}");
    assert!(stdout.contains("✔︎ Spinner finished"), "stdout: {stdout}");
    assert!(stdout.contains("> Exit"), "stdout: {stdout}");
    assert!(!stdout.contains("Tip:"), "stdout: {stdout}");
    assert!(stdout.contains("Run demo again"), "stdout: {stdout}");
    assert!(
        stderr.contains("Warning: This is a warning"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("Error: This is an error"),
        "stderr: {stderr}"
    );
    assert!(!stdout.contains("Chip:"), "stdout: {stdout}");
}

#[cfg(target_os = "macos")]
#[test]
fn demo_no_emoji_flag_and_env_use_text_labels() {
    let flagged = run(&["--demo", "--no-emoji"], &[]);
    assert!(flagged.status.success());
    let stdout = String::from_utf8_lossy(&flagged.stdout);
    assert!(!stdout.contains("✔︎"), "stdout: {stdout}");
    assert!(!stdout.contains("🍺"), "stdout: {stdout}");
    assert!(stdout.contains("(ok)"), "stdout: {stdout}");
    assert!(stdout.contains("(warning)"), "stdout: {stdout}");
    assert!(stdout.contains("(error)"), "stdout: {stdout}");
    assert!(stdout.contains("Spinner finished (ok)"), "stdout: {stdout}");
    assert!(stdout.contains("> Exit"), "stdout: {stdout}");

    let from_env = run(&["--demo"], &[("WORT_NO_EMOJI", "1")]);
    assert!(from_env.status.success());
    let stdout = String::from_utf8_lossy(&from_env.stdout);
    assert!(!stdout.contains("🍺"), "stdout: {stdout}");
    assert!(stdout.contains("(ok)"), "stdout: {stdout}");
}

#[cfg(target_os = "macos")]
#[test]
fn demo_no_color_output_is_plain() {
    let output = run(&["--demo", "--no-color"], &[]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains('\x1b'), "stdout: {stdout}");
    assert!(!stderr.contains('\x1b'), "stderr: {stderr}");
}
