//! Log files of an instance: listing and tail reading.

use crate::{instance::Instance, CoreError};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFile {
    pub name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub modified: u64,
}

fn secs(t: std::io::Result<SystemTime>) -> u64 {
    t.ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

/// Plain-text `.log` files under `logs/`, newest first. Compressed
/// (`.log.gz`) history files are skipped.
pub fn list_logs(inst: &Instance) -> Vec<LogFile> {
    let dir = inst.game_dir().join("logs");
    let mut out: Vec<LogFile> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "log"))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some(LogFile {
                name: e.file_name().to_string_lossy().into_owned(),
                path: e.path(),
                size_bytes: m.len(),
                modified: secs(m.modified()),
            })
        })
        .collect();
    out.sort_by_key(|x| std::cmp::Reverse(x.modified));
    out
}

/// Last `max_bytes` of a log file decoded as lossy UTF-8, capped at
/// `max_lines` trailing lines.
pub fn read_log_tail(path: &Path, max_bytes: u64, max_lines: usize) -> Result<String, CoreError> {
    let mut f = fs::File::open(path)?;
    let len = f.metadata()?.len();
    if len > max_bytes {
        f.seek(SeekFrom::End(-(max_bytes as i64)))?;
    }
    let mut buf = Vec::new();
    f.take(max_bytes).read_to_end(&mut buf)?;
    let text = String::from_utf8_lossy(&buf);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    Ok(lines[start..].join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn tail_keeps_last_lines() {
        let dir = std::env::temp_dir().join(format!("koko-logs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("latest.log");
        let mut f = fs::File::create(&p).unwrap();
        for i in 0..100 {
            writeln!(f, "line {i}").unwrap();
        }
        drop(f);
        let tail = read_log_tail(&p, 1 << 20, 10).unwrap();
        assert!(tail.contains("line 99"));
        assert!(!tail.contains("line 10"));
        let tail = read_log_tail(&p, 16, 100).unwrap();
        assert!(tail.len() <= 32);
        fs::remove_dir_all(&dir).unwrap();
    }
}
