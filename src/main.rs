use std::io;
use std::io::IsTerminal;
use std::time::Duration;

use clap::Parser;
use sysinfo::System;
use wort::{Color, Output, Status};

#[derive(Debug, Clone, PartialEq)]
struct Metrics {
    chip: String,
    os: String,
    memory_used: u64,
    memory_total: u64,
    uptime_secs: u64,
    shell: Option<String>,
}

#[derive(Debug, Parser)]
#[command(
    name = "wort_fetch",
    version,
    about = "Display macOS system information in Neofetch style",
    color = clap::ColorChoice::Never
)]
struct Cli {
    /// Disable colored output
    #[arg(long)]
    no_color: bool,
    /// Show all wort library capabilities
    #[arg(long)]
    demo: bool,
    /// Disable emoji output
    #[arg(long)]
    no_emoji: bool,
}

fn format_bytes(bytes: u64) -> String {
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * MIB;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    }
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

const LOGO: &str = r#"                    'c.
                 ,xNMM.
               .OMMMMo
               lMM"
     .;loddo:.  .olloddol;.
   cKMMMMMMMMMMNWMMMMMMMMMM0:
 .KMMMMMMMMMMMMMMMMMMMMMMMWd.
 XMMMMMMMMMMMMMMMMMMMMMMMX.
;MMMMMMMMMMMMMMMMMMMMMMMM:
:MMMMMMMMMMMMMMMMMMMMMMMM:
.MMMMMMMMMMMMMMMMMMMMMMMMX.
 kMMMMMMMMMMMMMMMMMMMMMMMMWd.
 'XMMMMMMMMMMMMMMMMMMMMMMMMMMk
  'XMMMMMMMMMMMMMMMMMMMMMMMMMMK.
    kMMMMMMMMMMMMMMMMMMMMMMd
     ;KMMMMMMMWXXWMMMMMMMk.
       "cooc*"    "*coo'"#;

fn collect_metrics() -> Result<Metrics, String> {
    let system = System::new_all().map_err(|err| format!("failed to read system info: {err}"))?;
    let chip = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_owned())
        .filter(|brand| !brand.is_empty())
        .unwrap_or_else(|| "Unknown".to_owned());
    let os = System::long_os_version()
        .ok()
        .filter(|version| !version.trim().is_empty())
        .or_else(|| System::os_version().ok())
        .unwrap_or_else(|| "Unknown".to_owned());
    let uptime_secs = System::uptime().map_err(|err| format!("failed to read uptime: {err}"))?;
    let shell = std::env::var("SHELL")
        .ok()
        .filter(|value| !value.trim().is_empty());
    Ok(Metrics {
        chip,
        os,
        memory_used: system.used_memory(),
        memory_total: system.total_memory(),
        uptime_secs,
        shell,
    })
}

fn render_panel(out: &Output, header: &str, metrics: &Metrics) -> String {
    let logo_lines: Vec<&str> = LOGO.lines().collect();
    let shell = metrics.shell.as_deref().unwrap_or("unknown");
    let info = [
        out.bold(header),
        "-----------------------".to_owned(),
        format!("{}: {}", out.bold("Chip"), metrics.chip),
        format!("{}: {}", out.bold("OS"), metrics.os),
        format!(
            "{}: {} / {}",
            out.bold("Memory"),
            format_bytes(metrics.memory_used),
            format_bytes(metrics.memory_total)
        ),
        format!(
            "{}: {}",
            out.bold("Uptime"),
            format_uptime(metrics.uptime_secs)
        ),
        format!("{}: {shell}", out.bold("Shell")),
    ];
    let logo_width = logo_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let height = logo_lines.len().max(info.len());
    let mut panel = String::new();
    for index in 0..height {
        let logo = logo_lines.get(index).copied().unwrap_or("");
        match info.get(index) {
            Some(line) => {
                panel.push_str(&format!("{logo:<logo_width$}  {line}\n"));
            }
            None => panel.push_str(&format!("{logo}\n")),
        }
    }
    panel
}

fn platform_supported(os: &str) -> bool {
    os == "macos"
}

fn unsupported_platform_message() -> &'static str {
    "wort_fetch was tested only on macOS"
}

fn user_at_host() -> String {
    let user = std::env::var("USER").unwrap_or_else(|_| "user".to_owned());
    let host = System::host_name().unwrap_or_else(|_| "host".to_owned());
    format!("{user}@{host}")
}

const DEMO_MENU: [&str; 2] = ["Exit", "Run demo again"];
const DEMO_DOWNLOAD_STEPS: u64 = 5;

fn spinner_demo_delay(is_terminal: bool) -> Duration {
    if is_terminal {
        Duration::from_secs(3)
    } else {
        Duration::ZERO
    }
}

fn component_demo_delay(is_terminal: bool) -> Duration {
    if is_terminal {
        Duration::from_secs(2)
    } else {
        Duration::ZERO
    }
}

fn download_step_delay(is_terminal: bool) -> Duration {
    if is_terminal {
        Duration::from_secs(1)
    } else {
        Duration::ZERO
    }
}

fn run_demo(out: &Output) {
    let pace = io::stdout().is_terminal();
    let pause = || std::thread::sleep(component_demo_delay(pace));

    out.heading("Bold text display");
    println!("{}", out.bold("Bold text"));
    pause();

    out.heading("Palette display");
    for (name, color) in [
        ("red", Color::Red),
        ("green", Color::Green),
        ("yellow", Color::Yellow),
        ("blue", Color::Blue),
        ("magenta", Color::Magenta),
        ("cyan", Color::Cyan),
        ("default", Color::Default),
    ] {
        println!("  {}", out.paint(name, color));
    }
    pause();

    out.heading("Statuses display");
    println!("  {}", out.status(Status::Success, "Success status"));
    println!("  {}", out.status(Status::Upgradable, "Upgradable status"));
    println!("  {}", out.status(Status::Warning, "Warning status"));
    println!("  {}", out.status(Status::Error, "Error status"));
    println!(
        "  {}",
        out.status(Status::Unavailable, "Unavailable status")
    );
    pause();

    out.heading("Downloading bottle manifests");
    println!(
        "{}",
        out.status_line(
            Status::Success,
            "Bottle Manifest wort-demo (0.1.0)",
            "Verified     16.5KB/ 16.5KB",
        )
    );
    pause();

    out.heading("Fetching downloads for: wort-demo");
    let progress = out.progress(DEMO_DOWNLOAD_STEPS);
    progress.set_message("Downloading bottle");
    for _ in 0..DEMO_DOWNLOAD_STEPS {
        progress.inc(1);
        std::thread::sleep(download_step_delay(pace));
    }
    progress.finish();
    println!(
        "{}",
        out.status_line(
            Status::Success,
            "Bottle wort-demo (0.1.0)",
            "Downloaded  156.0KB/156.0KB",
        )
    );
    pause();

    out.heading("Pouring wort-demo--0.1.0.arm64_tahoe.bottle.tar.gz");
    println!(
        "{}",
        out.summary("/opt/homebrew/Cellar/wort-demo/0.1.0: 13 files, 406.6KB")
    );
    pause();

    out.heading("Spinner display");
    let spinner = out.spinner("Spinner demo");
    std::thread::sleep(spinner_demo_delay(io::stderr().is_terminal()));
    drop(spinner);
    println!("{}", out.status(Status::Success, "Spinner finished"));
    pause();

    out.heading("Caveats");
    out.warning("This is a warning");
    out.error("This is an error");
    println!("{}", out.bold("Done"));
    pause();

    out.heading("Menu display");
}

fn demo_loop(out: &Output) -> io::Result<()> {
    loop {
        run_demo(out);
        match out.select(&DEMO_MENU, 0)? {
            Some(1) => continue,
            _ => return Ok(()),
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let out = Output::detect();
    let out = if cli.no_color { out.no_color() } else { out };
    let out = if cli.no_emoji { out.no_emoji() } else { out };

    if !platform_supported(std::env::consts::OS) {
        out.error(unsupported_platform_message());
        std::process::exit(1);
    }

    if cli.demo {
        if let Err(err) = demo_loop(&out) {
            out.error(&format!("demo failed: {err}"));
            std::process::exit(1);
        }
        return;
    }

    out.heading("Collecting system information");
    let spinner = out.spinner("Probing system");
    let result = collect_metrics();
    spinner.finish();

    let metrics = match result {
        Ok(metrics) => metrics,
        Err(message) => {
            out.error(&message);
            std::process::exit(1);
        }
    };

    if metrics.shell.is_none() {
        out.warning("SHELL is not set; shell information is unavailable");
    }

    let progress = out.progress(5);
    progress.set_message("Building panel");
    for _ in 0..5 {
        progress.inc(1);
    }
    progress.finish();

    print!("{}", render_panel(&out, &user_at_host(), &metrics));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_no_color_flag() {
        let cli = Cli::try_parse_from(["wort_fetch"]).unwrap();
        assert!(!cli.no_color);
        let cli = Cli::try_parse_from(["wort_fetch", "--no-color"]).unwrap();
        assert!(cli.no_color);
    }

    #[test]
    fn help_and_version_are_plain_text() {
        let help = Cli::try_parse_from(["wort_fetch", "--help"]).unwrap_err();
        assert_eq!(help.kind(), clap::error::ErrorKind::DisplayHelp);
        let help = help.to_string();
        assert!(help.contains("--no-color"));
        assert!(help.contains("--no-emoji"));
        assert!(help.contains("--demo"));
        assert!(!help.contains('\x1b'));

        let version = Cli::try_parse_from(["wort_fetch", "--version"]).unwrap_err();
        assert_eq!(version.kind(), clap::error::ErrorKind::DisplayVersion);
        assert_eq!(version.to_string().trim(), "wort_fetch 0.1.0");
    }

    #[test]
    fn cli_parses_demo_flag() {
        let cli = Cli::try_parse_from(["wort_fetch"]).unwrap();
        assert!(!cli.demo);
        let cli = Cli::try_parse_from(["wort_fetch", "--demo"]).unwrap();
        assert!(cli.demo);
    }

    #[test]
    fn cli_parses_no_emoji_flag() {
        let cli = Cli::try_parse_from(["wort_fetch"]).unwrap();
        assert!(!cli.no_emoji);
        let cli = Cli::try_parse_from(["wort_fetch", "--no-emoji"]).unwrap();
        assert!(cli.no_emoji);
    }

    #[test]
    fn demo_spinner_delay_is_at_least_three_seconds_on_tty() {
        assert!(spinner_demo_delay(true) >= Duration::from_secs(3));
        assert_eq!(spinner_demo_delay(false), Duration::ZERO);
    }

    #[test]
    fn component_delay_is_two_seconds_on_tty() {
        assert_eq!(component_demo_delay(true), Duration::from_secs(2));
        assert_eq!(component_demo_delay(false), Duration::ZERO);
    }

    #[test]
    fn downloading_bottle_progress_lasts_five_seconds_on_tty() {
        let tty_total: Duration = (0..DEMO_DOWNLOAD_STEPS)
            .map(|_| download_step_delay(true))
            .sum();
        assert_eq!(tty_total, Duration::from_secs(5));
        let pipe_total: Duration = (0..DEMO_DOWNLOAD_STEPS)
            .map(|_| download_step_delay(false))
            .sum();
        assert_eq!(pipe_total, Duration::ZERO);
    }

    #[test]
    fn formats_bytes_in_mib_and_gib() {
        assert_eq!(format_bytes(0), "0.0 MiB");
        assert_eq!(format_bytes(512 * 1024 * 1024), "512.0 MiB");
        assert_eq!(format_bytes(1536 * 1024 * 1024), "1.5 GiB");
        assert_eq!(format_bytes(16 * 1024 * 1024 * 1024), "16.0 GiB");
    }

    #[test]
    fn formats_uptime_in_days_hours_minutes() {
        assert_eq!(format_uptime(0), "0m");
        assert_eq!(format_uptime(59), "0m");
        assert_eq!(format_uptime(65), "1m");
        assert_eq!(format_uptime(3_660), "1h 1m");
        assert_eq!(format_uptime(90_061), "1d 1h 1m");
    }

    #[test]
    fn platform_gate_accepts_only_macos() {
        assert!(platform_supported("macos"));
        assert!(!platform_supported("linux"));
        assert!(!platform_supported("windows"));
        assert_eq!(
            unsupported_platform_message(),
            "wort_fetch was tested only on macOS"
        );
    }

    #[test]
    fn panel_renders_logo_and_metrics_without_ansi() {
        const GIB: u64 = 1024 * 1024 * 1024;
        let out = Output::plain();
        let metrics = Metrics {
            chip: "Apple M2".to_owned(),
            os: "macOS 15.1".to_owned(),
            memory_used: 8 * GIB,
            memory_total: 16 * GIB,
            uptime_secs: 3_660,
            shell: Some("/bin/zsh".to_owned()),
        };
        let panel = render_panel(&out, "user@host", &metrics);
        assert!(panel.lines().count() >= 10);
        assert!(panel.contains("user@host"));
        assert!(panel.contains("Chip: Apple M2"));
        assert!(panel.contains("OS: macOS 15.1"));
        assert!(panel.contains("Memory: 8.0 GiB / 16.0 GiB"));
        assert!(panel.contains("Uptime: 1h 1m"));
        assert!(panel.contains("Shell: /bin/zsh"));
        assert!(!panel.contains('\x1b'));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn collects_non_empty_metrics_on_macos() {
        let metrics = collect_metrics().expect("metrics");
        assert!(!metrics.chip.is_empty());
        assert!(!metrics.os.is_empty());
        assert!(metrics.memory_total > 0);
        assert!(metrics.memory_used <= metrics.memory_total);
    }
}
