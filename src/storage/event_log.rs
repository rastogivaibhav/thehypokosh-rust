use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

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
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)?;
        writeln!(file, "{}", serde_json::to_string(event)?)?;
        Ok(())
    }

    pub fn replay(&self) -> Result<Vec<ReasoningEvent>> {
        let file = fs::File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut events = Vec::new();
        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            events.push(serde_json::from_str(&line)?);
        }
        Ok(events)
    }
}
