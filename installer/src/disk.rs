//! Определение дисков через `sysctl kern.disks` (с fallback на `geom disk list`).

use std::process::Command;

/// Найденный диск.
#[derive(Debug, Clone)]
pub struct Disk {
    /// Имя устройства, напр. `ada0`, `nvd0`, `da0`.
    pub name: String,
    /// Размер в байтах (если удалось определить).
    pub size_bytes: Option<u64>,
    /// Человекочитаемый размер.
    pub size_human: String,
}

/// Список дисков. Пустой, если ничего не найдено или sysctl недоступен.
pub fn list_disks() -> Vec<Disk> {
    let mut disks = list_disks_sysctl();
    if disks.is_empty() {
        disks = list_disks_geom();
    }
    disks
}

fn list_disks_sysctl() -> Vec<Disk> {
    let out = match Command::new("sysctl").arg("-n").arg("kern.disks").output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|name| {
            let size = disk_size_bytes(name);
            Disk {
                name: name.to_string(),
                size_bytes: size,
                size_human: size.map(human_size).unwrap_or_else(|| "?".into()),
            }
        })
        .collect()
}

fn list_disks_geom() -> Vec<Disk> {
    let out = match Command::new("geom").args(["disk", "list"]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut disks = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Geom name:") {
            current = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("Mediasize:") {
            if let Some(name) = current.take() {
                let size = parse_size(rest);
                disks.push(Disk {
                    size_bytes: size,
                    size_human: size.map(human_size).unwrap_or_else(|| "?".into()),
                    name,
                });
            }
        }
    }
    disks
}

/// Размер диска в байтах через `diskinfo <dev>`. Возвращает None при
/// неопределённости. Поля вывода diskinfo: name sectorsize mediasize_bytes
/// mediasize_sectors ... — берём поле индекса 2 (байты).
fn disk_size_bytes(name: &str) -> Option<u64> {
    let out = Command::new("diskinfo").arg(name).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout);
    s.split_whitespace()
        .nth(2)
        .and_then(|v| v.parse::<u64>().ok())
}

fn parse_size(s: &str) -> Option<u64> {
    // "123.4G" / "500M" / "1T"
    let s = s.trim();
    let num_end = s
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(s.len());
    let (num, unit) = s.split_at(num_end);
    let val: f64 = num.trim().parse().ok()?;
    let mult = match unit.trim().to_ascii_uppercase().as_str() {
        "T" | "TB" | "TIB" => 1u64 << 40,
        "G" | "GB" | "GIB" => 1u64 << 30,
        "M" | "MB" | "MIB" => 1u64 << 20,
        "K" | "KB" | "KIB" => 1u64 << 10,
        _ => 1,
    };
    Some((val * mult as f64) as u64)
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut u = 0;
    while size >= 1024.0 && u < UNITS.len() - 1 {
        size /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} {}", UNITS[u])
    } else {
        format!("{size:.1} {}", UNITS[u])
    }
}