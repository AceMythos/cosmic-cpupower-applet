use std::fs;
use std::path::Path;
use std::process::Command;

const CPU0_PATH: &str = "/sys/devices/system/cpu/cpu0/cpufreq";
const INTEL_NO_TURBO: &str = "/sys/devices/system/cpu/intel_pstate/no_turbo";
const BOOST_PATH: &str = "/sys/devices/system/cpu/cpufreq/boost";

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub min_limit_khz: u64,
    pub max_limit_khz: u64,
    pub scaling_min_khz: u64,
    pub scaling_max_khz: u64,
    #[expect(dead_code)]
    pub cur_freq_khz: u64,
    pub governor: String,
    pub available_governors: Vec<String>,
    #[expect(dead_code)]
    pub turbo_available: bool,
    pub turbo_enabled: bool,
    pub min_percent: u32,
    pub max_percent: u32,
    pub cur_freq_ghz: f64,
}

fn read_sysfs(path: &str) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .map_err(|e| format!("Failed to read {}: {}", e, path))
}

fn write_sysfs_pkexec(commands: &[(String, String)]) -> Result<(), String> {
    let mut script = String::new();
    for (path, value) in commands {
        script.push_str(&format!("echo '{}' > '{}'; ", value, path));
    }

    let status = Command::new("pkexec")
        .args(["--action", "com.system76.CosmicCpupowerApplet.setcpufreq", "sh", "-c", &script])
        .status()
        .map_err(|e| format!("Failed to execute pkexec: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("pkexec failed with code {:?}", status.code()))
    }
}

fn get_cpu_cpufreq_dirs() -> Result<Vec<String>, String> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir("/sys/devices/system/cpu").map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("cpu") && name[3..].chars().all(|c| c.is_ascii_digit()) {
            let cpufreq = format!("/sys/devices/system/cpu/{}/cpufreq", name);
            if Path::new(&cpufreq).exists() {
                dirs.push(cpufreq);
            }
        }
    }
    Ok(dirs)
}

pub fn get_cpu_info() -> Result<CpuInfo, String> {
    if !Path::new(CPU0_PATH).exists() {
        return Err("CPU frequency scaling not available on this system".into());
    }

    let min_limit = read_sysfs(&format!("{CPU0_PATH}/cpuinfo_min_freq"))?
        .parse::<u64>()
        .unwrap_or(0);
    let max_limit = read_sysfs(&format!("{CPU0_PATH}/cpuinfo_max_freq"))?
        .parse::<u64>()
        .unwrap_or(1);
    let governor = read_sysfs(&format!("{CPU0_PATH}/scaling_governor"))?;
    let available = read_sysfs(&format!("{CPU0_PATH}/scaling_available_governors"))?;
    let cur_freq = read_sysfs(&format!("{CPU0_PATH}/scaling_cur_freq"))?
        .parse::<u64>()
        .unwrap_or(0);
    let min_freq = read_sysfs(&format!("{CPU0_PATH}/scaling_min_freq"))?
        .parse::<u64>()
        .unwrap_or(min_limit);
    let max_freq = read_sysfs(&format!("{CPU0_PATH}/scaling_max_freq"))?
        .parse::<u64>()
        .unwrap_or(max_limit);

    let available_governors: Vec<String> = available.split_whitespace().map(String::from).collect();

    let (turbo_available, turbo_enabled) = if Path::new(INTEL_NO_TURBO).exists() {
        let v = read_sysfs(INTEL_NO_TURBO)?;
        (true, v == "0")
    } else if Path::new(BOOST_PATH).exists() {
        let v = read_sysfs(BOOST_PATH)?;
        (true, v == "1")
    } else {
        (false, true)
    };

    let range = max_limit.saturating_sub(min_limit);
    let min_percent = if range > 0 {
        ((min_freq.saturating_sub(min_limit)) * 100 / range) as u32
    } else {
        0
    };
    let max_percent = if range > 0 {
        ((max_freq.saturating_sub(min_limit)) * 100 / range) as u32
    } else {
        100
    };

    let cur_freq_ghz = cur_freq as f64 / 1_000_000.0;

    Ok(CpuInfo {
        min_limit_khz: min_limit,
        max_limit_khz: max_limit,
        scaling_min_khz: min_freq,
        scaling_max_khz: max_freq,
        cur_freq_khz: cur_freq,
        governor,
        available_governors,
        turbo_available,
        turbo_enabled,
        min_percent: min_percent.min(100),
        max_percent: max_percent.min(100),
        cur_freq_ghz,
    })
}

pub fn set_min_percent(percent: u32, info: &CpuInfo) -> Result<(), String> {
    let freq_khz = info.min_limit_khz
        + (info.max_limit_khz.saturating_sub(info.min_limit_khz)) * percent as u64 / 100;
    let freq_khz = freq_khz.clamp(info.min_limit_khz, info.max_limit_khz);

    let dirs = get_cpu_cpufreq_dirs()?;
    let commands: Vec<_> = dirs
        .iter()
        .map(|d| (format!("{d}/scaling_min_freq"), freq_khz.to_string()))
        .collect();

    write_sysfs_pkexec(&commands)
}

pub fn set_max_percent(percent: u32, info: &CpuInfo) -> Result<(), String> {
    let freq_khz = info.min_limit_khz
        + (info.max_limit_khz.saturating_sub(info.min_limit_khz)) * percent as u64 / 100;
    let freq_khz = freq_khz.clamp(info.min_limit_khz, info.max_limit_khz);

    let dirs = get_cpu_cpufreq_dirs()?;
    let commands: Vec<_> = dirs
        .iter()
        .map(|d| (format!("{d}/scaling_max_freq"), freq_khz.to_string()))
        .collect();

    write_sysfs_pkexec(&commands)
}

pub fn set_governor(governor: &str) -> Result<(), String> {
    let dirs = get_cpu_cpufreq_dirs()?;
    let commands: Vec<_> = dirs
        .iter()
        .map(|d| (format!("{d}/scaling_governor"), governor.to_string()))
        .collect();
    write_sysfs_pkexec(&commands)
}

pub fn set_turbo(enabled: bool) -> Result<(), String> {
    let intel_val = if enabled { "0" } else { "1" };
    let boost_val = if enabled { "1" } else { "0" };

    if Path::new(INTEL_NO_TURBO).exists() {
        write_sysfs_pkexec(&[(INTEL_NO_TURBO.to_string(), intel_val.to_string())])
    } else if Path::new(BOOST_PATH).exists() {
        write_sysfs_pkexec(&[(BOOST_PATH.to_string(), boost_val.to_string())])
    } else {
        Err("Turbo/boost control not available".into())
    }
}
