use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::Result;
use crate::model::{CausalEdge, FactId, HyperEdge, TemporalFact};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ReasoningEvent {
    FactAdded {
        fact: TemporalFact,
    },
    CausalEdgeAdded {
        edge: CausalEdge,
    },
    HyperEdgeAdded {
        edge: HyperEdge,
    },
    FactSuperseded {
        old_id: FactId,
        new_id: FactId,
    },
    ValidityUpdated {
        fact_id: FactId,
        new_valid_until: Option<DateTime<Utc>>,
    },
    TrajectoryCompleted {
        session_id: String,
        step_count: usize,
        final_stability: f64,
        escape_count: u32,
    },
}

#[derive(Debug, Clone)]
pub struct EventLog {
    pub path: PathBuf,
}

impl EventLog {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let dir = root.as_ref().join("reasoning");
        fs::create_dir_all(&dir)?;
        let path = dir.join("events.jsonl");
        if !path.exists() {
            fs::File::create(&path)?;
        }
        Ok(Self { path })
    }

    pub fn append(&self, event: &ReasoningEvent) -> Result<()> {
        let _lock = self.acquire_lock()?;
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)?;
        let line = serde_json::to_string(event)?;
        file.write_all(line.as_bytes())?;
        file.write_all(b"\n")?;
        Ok(())
    }

    pub fn replay(&self) -> Result<Vec<ReasoningEvent>> {
        let file = fs::File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut events = Vec::new();
        for (idx, line) in reader.lines().enumerate() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str(&line) {
                Ok(event) => events.push(event),
                Err(err) if err.is_eof() && is_last_non_empty_line(idx, &self.path)? => break,
                Err(err) => return Err(err.into()),
            }
        }
        Ok(events)
    }

    fn lock_path(&self) -> PathBuf {
        self.path.with_extension("jsonl.lock")
    }

    fn acquire_lock(&self) -> Result<LockGuard> {
        let lock_path = self.lock_path();
        loop {
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(mut file) => {
                    file.set_len(0)?;
                    writeln!(file, "{}", current_millis())?;
                    return Ok(LockGuard {
                        path: lock_path,
                        _file: file,
                    });
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        ErrorKind::AlreadyExists | ErrorKind::PermissionDenied
                    ) =>
                {
                    if self.try_recover_stale_lock(&lock_path)? {
                        continue;
                    }
                    sleep(Duration::from_millis(5));
                }
                Err(err) => return Err(err.into()),
            }
        }
    }

    fn try_recover_stale_lock(&self, lock_path: &Path) -> Result<bool> {
        let raw = match fs::read_to_string(lock_path) {
            Ok(raw) => raw,
            Err(_) => return Ok(false),
        };
        let created_at = match raw.trim().parse::<u128>() {
            Ok(value) => value,
            Err(_) => {
                let _ = fs::remove_file(lock_path);
                return Ok(true);
            }
        };
        let now = current_millis();
        if now.saturating_sub(created_at) > 30_000 {
            let _ = fs::remove_file(lock_path);
            return Ok(true);
        }
        Ok(false)
    }
}

struct LockGuard {
    path: PathBuf,
    _file: fs::File,
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn current_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

fn is_last_non_empty_line(line_index: usize, path: &Path) -> Result<bool> {
    let file = fs::File::open(path)?;
    let reader = BufReader::new(file);
    let mut seen_non_empty = 0usize;
    let mut last_index = None;
    for (idx, line) in reader.lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        seen_non_empty += 1;
        last_index = Some(idx);
    }
    Ok(seen_non_empty > 0 && last_index == Some(line_index))
}
