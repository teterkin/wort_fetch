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
    host: String,
    kernel: String,
    gpu: String,
    display: String,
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

fn command_stdout(program: &str, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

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
    let host = command_stdout("sysctl", &["-n", "hw.model"]).unwrap_or_else(|| {
        System::host_name()
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Unknown".to_owned())
    });
    let kernel = System::kernel_version()
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "Unknown".to_owned());
    let displays = command_stdout("system_profiler", &["SPDisplaysDataType"])
        .map(|text| parse_displays(&text))
        .unwrap_or(DisplayInfo {
            gpu: "Unknown".to_owned(),
            display: "Unknown".to_owned(),
        });
    let uptime_secs = System::uptime().map_err(|err| format!("failed to read uptime: {err}"))?;
    let shell = std::env::var("SHELL")
        .ok()
        .filter(|value| !value.trim().is_empty());
    Ok(Metrics {
        chip,
        os,
        host,
        kernel,
        gpu: displays.gpu,
        display: displays.display,
        memory_used: system.used_memory(),
        memory_total: system.total_memory(),
        uptime_secs,
        shell,
    })
}

fn color_enabled(out: &Output) -> bool {
    out.paint("x", Color::Red) != "x"
}

fn field(out: &Output, label: &str, value: &str) -> String {
    format!("{}: {value}", out.paint(label, Color::Cyan))
}

fn render_panel(out: &Output, user: &str, host: &str, metrics: &Metrics) -> String {
    let logo_lines: Vec<&str> = LOGO.lines().collect();
    let shell = metrics.shell.as_deref().unwrap_or("unknown");
    let header = format!(
        "{}{}{}",
        out.paint(user, Color::Magenta),
        "@",
        out.paint(host, Color::Cyan)
    );
    let separator = "-".repeat(user.chars().count() + 1 + host.chars().count());
    let mut info = vec![
        header,
        separator,
        field(out, "OS", &metrics.os),
        field(out, "Host", &metrics.host),
        field(out, "Kernel", &metrics.kernel),
        field(out, "Uptime", &format_uptime(metrics.uptime_secs)),
        field(out, "Shell", shell),
        field(out, "Chip", &metrics.chip),
        field(out, "GPU", &metrics.gpu),
        field(out, "Display", &metrics.display),
        field(
            out,
            "Memory",
            &format!(
                "{} / {}{}",
                format_bytes(metrics.memory_used),
                format_bytes(metrics.memory_total),
                if metrics.chip.starts_with("Apple") {
                    " (Unified)"
                } else {
                    ""
                }
            ),
        ),
    ];
    if color_enabled(out) {
        let blocks = [
            Color::Red,
            Color::Green,
            Color::Yellow,
            Color::Blue,
            Color::Magenta,
            Color::Cyan,
            Color::Default,
        ]
        .into_iter()
        .map(|color| out.paint("██", color))
        .collect::<Vec<_>>()
        .join("");
        info.push(String::new());
        info.push(blocks);
    }

    let logo_width = logo_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let height = logo_lines.len().max(info.len());
    let mut panel = String::new();
    for index in 0..height {
        let logo = logo_lines.get(index).copied().unwrap_or("");
        let padding = " ".repeat(logo_width.saturating_sub(logo.chars().count()));
        let colored_logo = out.paint(logo, Color::Green);
        match info.get(index) {
            Some(line) => {
                panel.push_str(&format!("{colored_logo}{padding}  {line}\n"));
            }
            None => panel.push_str(&format!("{colored_logo}\n")),
        }
    }
    panel
}

fn render_hint(out: &Output) -> String {
    format!(
        "Tip: wort_fetch {} — list options, wort_fetch {} — see wort library capabilities",
        out.paint("--help", Color::Cyan),
        out.paint("--demo", Color::Cyan)
    )
}

fn platform_supported(os: &str) -> bool {
    os == "macos"
}

fn unsupported_platform_message() -> &'static str {
    "wort_fetch was tested only on macOS"
}

fn user_and_host() -> (String, String) {
    let user = std::env::var("USER").unwrap_or_else(|_| "user".to_owned());
    let host = System::host_name().unwrap_or_else(|_| "host".to_owned());
    (user, host)
}

const DEMO_MENU: [&str; 2] = ["Exit", "Run demo again"];
const DEMO_DOWNLOAD_STEPS: u64 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
struct DisplayInfo {
    gpu: String,
    display: String,
}

fn parse_displays(output: &str) -> DisplayInfo {
    let mut chipset = None;
    let mut cores = None;
    let mut ui_looks_like = None;
    let mut resolution = None;

    for line in output.lines() {
        let line = line.trim();
        let store = |slot: &mut Option<String>, value: &str| {
            if slot.is_none() {
                let value = value.trim();
                if !value.is_empty() {
                    *slot = Some(value.to_owned());
                }
            }
        };
        if let Some(value) = line.strip_prefix("Chipset Model:") {
            store(&mut chipset, value);
        } else if let Some(value) = line.strip_prefix("Total Number of Cores:") {
            store(&mut cores, value);
        } else if let Some(value) = line.strip_prefix("UI Looks like:") {
            store(&mut ui_looks_like, value);
        } else if let Some(value) = line.strip_prefix("Resolution:") {
            store(&mut resolution, value);
        }
    }

    let gpu = match (chipset, cores) {
        (Some(model), Some(cores)) => format!("{model} ({cores} cores)"),
        (Some(model), None) => model,
        (None, _) => "Unknown".to_owned(),
    };
    let display = ui_looks_like
        .or_else(|| {
            resolution.map(|value| value.split(" (").next().unwrap_or(&value).trim().to_owned())
        })
        .unwrap_or_else(|| "Unknown".to_owned());

    DisplayInfo { gpu, display }
}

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

fn demo_rerun_separator(choice: Option<usize>) -> Option<&'static str> {
    if choice == Some(1) { Some("---") } else { None }
}

fn demo_loop(out: &Output) -> io::Result<()> {
    loop {
        run_demo(out);
        let choice = out.select(&DEMO_MENU, 0)?;
        match demo_rerun_separator(choice) {
            Some(separator) => {
                println!("{separator}");
                continue;
            }
            None => return Ok(()),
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
    let metrics = match collect_metrics() {
        Ok(metrics) => metrics,
        Err(message) => {
            out.error(&message);
            std::process::exit(1);
        }
    };

    if metrics.shell.is_none() {
        out.warning("SHELL is not set; shell information is unavailable");
    }

    let (user, host) = user_and_host();
    print!("{}", render_panel(&out, &user, &host, &metrics));
    println!();
    println!("{}", render_hint(&out));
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
        assert_eq!(version.to_string().trim(), "wort_fetch 0.2.0");
    }

    #[test]
    fn cli_parses_demo_flag() {
        let cli = Cli::try_parse_from(["wort_fetch"]).unwrap();
        assert!(!cli.demo);
        let cli = Cli::try_parse_from(["wort_fetch", "--demo"]).unwrap();
        assert!(cli.demo);
    }

    #[test]
    fn rerun_demo_choice_adds_separator() {
        assert_eq!(demo_rerun_separator(Some(1)), Some("---"));
        assert_eq!(demo_rerun_separator(Some(0)), None);
        assert_eq!(demo_rerun_separator(None), None);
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
    fn parses_gpu_and_display_from_system_profiler() {
        let sample = r#"Graphics/Displays:

    Apple M5:

      Chipset Model: Apple M5
      Type: GPU
      Bus: Built-In
      Total Number of Cores: 10
      Vendor: Apple (0x106b)
      Metal Support: Metal 4
      Displays:
        DELL U2722DE:
          Resolution: 2560 x 1440 (QHD/WQHD - Wide Quad High Definition)
          UI Looks like: 2560 x 1440 @ 60.00Hz
          Main Display: Yes
          Mirror: Off
          Online: Yes
          Rotation: Supported
"#;
        let info = parse_displays(sample);
        assert_eq!(info.gpu, "Apple M5 (10 cores)");
        assert_eq!(info.display, "2560 x 1440 @ 60.00Hz");
    }

    #[test]
    fn display_parser_falls_back_to_resolution_and_unknown() {
        let fallback = "Chipset Model: Intel Iris\n Displays:\n Resolution: 1920 x 1080 (FHD)\n";
        let info = parse_displays(fallback);
        assert_eq!(info.gpu, "Intel Iris");
        assert_eq!(info.display, "1920 x 1080");

        let empty = parse_displays("");
        assert_eq!(empty.gpu, "Unknown");
        assert_eq!(empty.display, "Unknown");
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
            chip: "Apple M5".to_owned(),
            os: "macOS 26.7.3 Tahoe".to_owned(),
            host: "Mac17,3".to_owned(),
            kernel: "25.6.0".to_owned(),
            gpu: "Apple M5 (10 cores)".to_owned(),
            display: "2560 x 1440 @ 60.00Hz".to_owned(),
            memory_used: 8 * GIB,
            memory_total: 16 * GIB,
            uptime_secs: 3_660,
            shell: Some("/bin/zsh".to_owned()),
        };
        let panel = render_panel(&out, "user", "host", &metrics);
        assert!(panel.lines().count() >= 10);
        assert!(panel.contains("user@host"));
        assert!(panel.contains("---------"));
        assert!(panel.contains("OS: macOS 26.7.3 Tahoe"));
        assert!(panel.contains("Host: Mac17,3"));
        assert!(panel.contains("Kernel: 25.6.0"));
        assert!(panel.contains("Uptime: 1h 1m"));
        assert!(panel.contains("Shell: /bin/zsh"));
        assert!(panel.contains("Chip: Apple M5"));
        assert!(panel.contains("GPU: Apple M5 (10 cores)"));
        assert!(panel.contains("Display: 2560 x 1440 @ 60.00Hz"));
        assert!(panel.contains("Memory: 8.0 GiB / 16.0 GiB (Unified)"));
        assert!(!panel.contains("██"));
        assert!(!panel.contains('\x1b'));
        let order = [
            "OS:", "Host:", "Kernel:", "Uptime:", "Shell:", "Chip:", "GPU:", "Display:", "Memory:",
        ];
        let mut last = 0;
        for field in order {
            let position = panel
                .find(field)
                .unwrap_or_else(|| panic!("missing {field}: {panel}"));
            assert!(position >= last, "out of order: {field}");
            last = position;
        }
    }

    #[test]
    fn hint_mentions_help_and_demo_without_ansi() {
        let text = render_hint(&Output::plain());
        assert!(text.contains("--help"), "hint: {text}");
        assert!(text.contains("--demo"), "hint: {text}");
        assert!(
            text.contains("see wort library capabilities"),
            "hint: {text}"
        );
        assert!(!text.contains('\x1b'));
    }

    #[test]
    fn memory_is_marked_unified_only_for_apple_silicon() {
        const GIB: u64 = 1024 * 1024 * 1024;
        let out = Output::plain();
        let mut metrics = Metrics {
            chip: "Apple M5".to_owned(),
            os: "macOS 26.7.3 Tahoe".to_owned(),
            host: "Mac17,3".to_owned(),
            kernel: "25.6.0".to_owned(),
            gpu: "Apple M5 (10 cores)".to_owned(),
            display: "2560 x 1440 @ 60.00Hz".to_owned(),
            memory_used: 8 * GIB,
            memory_total: 16 * GIB,
            uptime_secs: 3_660,
            shell: Some("/bin/zsh".to_owned()),
        };
        let apple = render_panel(&out, "user", "host", &metrics);
        assert!(apple.contains("Memory: 8.0 GiB / 16.0 GiB (Unified)"));
        metrics.chip = "Intel(R) Core(TM) i7".to_owned();
        let intel = render_panel(&out, "user", "host", &metrics);
        assert!(intel.contains("Memory: 8.0 GiB / 16.0 GiB"));
        assert!(!intel.contains("(Unified)"));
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
