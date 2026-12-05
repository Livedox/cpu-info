use std::env;
use std::fs;
use std::process::Command;
use std::thread;

const GREEN_BOLD: &str = "\x1b[1;92m";
const CYAN_BOLD: &str = "\x1b[1;36m";
const RESET: &str = "\x1b[0m";

fn main() {
    enable_windows_ansi();

    println!("{CYAN_BOLD}=== System & Hardware Info ==={RESET}");
    println!("OS:           {}", env::consts::OS);
    println!("Architecture: {}", env::consts::ARCH);

    if let Some(cpu_name) = get_cpu_model() {
        println!("Processor:    {}", cpu_name);
    }

    if let Ok(threads) = thread::available_parallelism() {
        println!("CPU Threads:  {}", threads);
    }

    if let Some(ram_gb) = get_total_ram_gb() {
        println!("Total RAM:    {:.1} GB", ram_gb);
    }

    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        let (short_level, desc) = detect_x86_64_level();
        println!("CPU Level:    {GREEN_BOLD}{short_level}{RESET} {desc}");
        print_big_green_banner(short_level);

        println!("\n{CYAN_BOLD}=== Supported CPU Features (x86) ==={RESET}");
        print_x86_features();
    }

    #[cfg(target_arch = "aarch64")]
    {
        let (short_level, desc) = detect_arm_level();
        println!("CPU Level:    {GREEN_BOLD}{short_level}{RESET} {desc}");
        print_big_green_banner(short_level);

        println!("\n{CYAN_BOLD}=== Supported CPU Features (ARM64) ==={RESET}");
        print_aarch64_features();
    }

    println!("\n{CYAN_BOLD}=== Supported Rust Targets ==={RESET}");
    print_rust_targets();

    let _ = std::io::stdin().read_line(&mut String::new());
}

/// Enables ANSI color escape sequences in Windows Console (cmd / PowerShell)
fn enable_windows_ansi() {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", ""]).status();
    }
}

fn print_big_green_banner(level: &str) {
    let art: &[&str] = match level {
        "x86-64-v4" => &[
            r"       ___   __         __   _  _               _  _   ",
            r"__  __( _ ) / /_       / /_ | || |        __   _| || |  ",
            r"\ \/ // _ \| '_ \ ___ | '_ \| || |_ _____ \ \ / / || |_ ",
            r" >  <| (_) | (_) |___|| (_) |__   _|_____| \ V /|__   _|",
            r"/_/\_\\___/ \___/      \___/   |_|          \_/    |_|  ",
        ],
        "x86-64-v3" => &[
            r"       ___   __         __   _  _               _____ ",
            r"__  __( _ ) / /_       / /_ | || |        __   _|___ / ",
            r"\ \/ // _ \| '_ \ ___ | '_ \| || |_ _____ \ \ / / |_ \ ",
            r" >  <| (_) | (_) |___|| (_) |__   _|_____| \ V / ___) |",
            r"/_/\_\\___/ \___/      \___/   |_|          \_/ |____/ ",
        ],
        "x86-64-v2" => &[
            r"       ___   __         __   _  _               ____  ",
            r"__  __( _ ) / /_       / /_ | || |        __   _|___ \ ",
            r"\ \/ // _ \| '_ \ ___ | '_ \| || |_ _____ \ \ / / __) |",
            r" >  <| (_) | (_) |___|| (_) |__   _|_____| \ V / / __/ ",
            r"/_/\_\\___/ \___/      \___/   |_|          \_/ |_____|",
        ],
        "x86-64-v1" => &[
            r"       ___   __         __   _  _               _ ",
            r"__  __( _ ) / /_       / /_ | || |        __   _/ |",
            r"\ \/ // _ \| '_ \ ___ | '_ \| || |_ _____ \ \ / / |",
            r" >  <| (_) | (_) |___|| (_) |__   _|_____| \ V /| |",
            r"/_/\_\\___/ \___/      \___/   |_|          \_/ |_|",
        ],
        "ARMv9 (SVE2)" => &[
            r"    _    ____  __  __        ___  ",
            r"   / \  |  _ \|  \/  |__   _/ _ \ ",
            r"  / _ \ | |_) | |\/| |\ \ / / (_) |",
            r" / ___ \|  _ <| |  | | \ V / \__, |",
            r"/_/   \_\_| \_\_|  |_|  \_/    /_/ ",
        ],
        "ARMv8.2+ (SVE)" => &[
            r"    _    ____  __  __        ___    ____  ",
            r"   / \  |  _ \|  \/  |__   _( _ )  |___ \ ",
            r"  / _ \ | |_) | |\/| |\ \ / / _ \    __) |",
            r" / ___ \|  _ <| |  | | \ V / (_) |  / __/ ",
            r"/_/   \_\_| \_\_|  |_|  \_/ \___(_)|_____|",
        ],
        _ => &[
            r"    _    ____  __  __        ___  ",
            r"   / \  |  _ \|  \/  |__   _( _ ) ",
            r"  / _ \ | |_) | |\/| |\ \ / / _ \ ",
            r" / ___ \|  _ <| |  | | \ V / (_) |",
            r"/_/   \_\_| \_\_|  |_|  \_/ \___/ ",
        ],
    };

    println!();
    for line in art {
        println!("{GREEN_BOLD}{line}{RESET}");
    }
}

fn get_cpu_model() -> Option<String> {
    if cfg!(target_os = "linux") {
        let cpuinfo = fs::read_to_string("/proc/cpuinfo").ok()?;
        for line in cpuinfo.lines() {
            if line.starts_with("model name")
                || line.starts_with("Model")
                || line.starts_with("Hardware")
            {
                if let Some(val) = line.split(':').nth(1) {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        return Some(trimmed.to_string());
                    }
                }
            }
        }
        if let Ok(dt_model) = fs::read_to_string("/proc/device-tree/model") {
            let trimmed = dt_model.trim_matches('\0').trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    } else if cfg!(target_os = "windows") {
        if let Ok(output) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_Processor).Name",
            ])
            .output()
        {
            let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !name.is_empty() {
                return Some(name);
            }
        }
        if let Ok(id) = env::var("PROCESSOR_IDENTIFIER") {
            return Some(id);
        }
    }
    None
}

fn get_total_ram_gb() -> Option<f64> {
    if cfg!(target_os = "linux") {
        let meminfo = fs::read_to_string("/proc/meminfo").ok()?;
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") {
                let kb: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
                return Some(kb / 1024.0 / 1024.0);
            }
        }
    } else if cfg!(target_os = "windows") {
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
            ])
            .output()
            .ok()?;
        let bytes: f64 = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse()
            .ok()?;
        return Some(bytes / 1024.0 / 1024.0 / 1024.0);
    }
    None
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn detect_x86_64_level() -> (&'static str, &'static str) {
    let v2 = is_x86_feature_detected!("sse4.2")
        && is_x86_feature_detected!("popcnt")
        && is_x86_feature_detected!("ssse3");

    let v3 = v2
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe");

    let v4 = v3
        && is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512vl");

    if v4 {
        ("x86-64-v4", "(AVX-512)")
    } else if v3 {
        ("x86-64-v3", "(AVX2, FMA, BMI2)")
    } else if v2 {
        ("x86-64-v2", "(SSE4.2, POPCNT)")
    } else {
        ("x86-64-v1", "(baseline x86_64)")
    }
}

#[cfg(target_arch = "aarch64")]
fn detect_arm_level() -> (&'static str, &'static str) {
    use std::arch::is_aarch64_feature_detected;

    if is_aarch64_feature_detected!("sve2") {
        ("ARMv9 (SVE2)", "(NEON, SVE2, AES, SHA)")
    } else if is_aarch64_feature_detected!("sve") {
        ("ARMv8.2+ (SVE)", "(NEON, SVE)")
    } else {
        ("ARMv8", "(NEON baseline)")
    }
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn print_x86_features() {
    let features = [
        ("SSE4.2", is_x86_feature_detected!("sse4.2")),
        ("AVX", is_x86_feature_detected!("avx")),
        ("AVX2", is_x86_feature_detected!("avx2")),
        ("AVX-512F", is_x86_feature_detected!("avx512f")),
        ("FMA", is_x86_feature_detected!("fma")),
        ("BMI1", is_x86_feature_detected!("bmi1")),
        ("BMI2", is_x86_feature_detected!("bmi2")),
        ("AES-NI", is_x86_feature_detected!("aes")),
        ("SHA", is_x86_feature_detected!("sha")),
        ("POPCNT", is_x86_feature_detected!("popcnt")),
    ];

    print_feature_groups(&features);
}

#[cfg(target_arch = "aarch64")]
fn print_aarch64_features() {
    use std::arch::is_aarch64_feature_detected;

    let features = [
        ("NEON", is_aarch64_feature_detected!("neon")),
        ("SVE", is_aarch64_feature_detected!("sve")),
        ("SVE2", is_aarch64_feature_detected!("sve2")),
        ("AES", is_aarch64_feature_detected!("aes")),
        ("SHA2", is_aarch64_feature_detected!("sha2")),
        ("SHA3", is_aarch64_feature_detected!("sha3")),
        ("CRC32", is_aarch64_feature_detected!("crc")),
        ("FP16", is_aarch64_feature_detected!("fp16")),
        ("DotProd", is_aarch64_feature_detected!("dotprod")),
        ("LSE (Atomics)", is_aarch64_feature_detected!("lse")),
    ];

    print_feature_groups(&features);
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64"))]
fn print_feature_groups(features: &[(&str, bool)]) {
    let supported: Vec<&str> = features
        .iter()
        .filter(|(_, has)| *has)
        .map(|(name, _)| *name)
        .collect();

    let unsupported: Vec<&str> = features
        .iter()
        .filter(|(_, has)| !*has)
        .map(|(name, _)| *name)
        .collect();

    println!("Enabled:      {GREEN_BOLD}{}{RESET}", supported.join(", "));
    if !unsupported.is_empty() {
        println!("Not present:  {}", unsupported.join(", "));
    }
}

fn print_rust_targets() {
    match env::consts::ARCH {
        "x86_64" => {
            println!("Linux:");
            println!("  • x86_64-unknown-linux-gnu      (standard dynamic glibc)");
            println!("  • x86_64-unknown-linux-musl     (static binary with musl)");
            println!("Windows:");
            println!("  • x86_64-pc-windows-msvc        (standard Windows, requires MSVC)");
            println!("  • x86_64-pc-windows-gnu         (MinGW toolchain, great for cross-compiling from Linux)");
        }
        "aarch64" => {
            println!("Linux:");
            println!("  • aarch64-unknown-linux-gnu     (standard 64-bit ARM)");
            println!("  • aarch64-unknown-linux-musl    (static 64-bit ARM)");
            println!("Windows:");
            println!("  • aarch64-pc-windows-msvc       (Windows on ARM64)");
        }
        "x86" => {
            println!("Linux:");
            println!("  • i686-unknown-linux-gnu");
            println!("  • i686-unknown-linux-musl");
            println!("Windows:");
            println!("  • i686-pc-windows-msvc");
            println!("  • i686-pc-windows-gnu");
        }
        other => {
            println!("Other architecture: {}", other);
        }
    }
}
