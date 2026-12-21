//! Finds mail by what it means, with a model that runs on this computer.

mod index;
mod ollama;
mod topic;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::storage::Database;

pub use index::{Progress, index, progress};
pub use ollama::Ollama;
pub use topic::{Edge, Node, Topic, topic};

pub const DEFAULT_MODEL: &str = "bge-m3";

#[derive(Debug, Error)]
pub enum SemanticError {
    #[error("Ollama does not answer on this computer")]
    NotRunning,
    #[error("Ollama does not have the model {0}")]
    MissingModel(String),
    #[error("Ollama answered: {0}")]
    Ollama(String),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

/// Turns texts into vectors, one for each.
pub trait Embedder {
    fn embed(&self, model: &str, texts: &[String]) -> Result<Vec<Vec<f32>>, SemanticError>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Off until the user turns it on.
    pub enabled: bool,
    pub model: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            model: DEFAULT_MODEL.into(),
        }
    }
}

const SETTINGS: &str = "semantic";

pub fn settings(database: &Database) -> rusqlite::Result<Settings> {
    let stored: Option<String> = database
        .connection()
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [SETTINGS],
            |row| row.get(0),
        )
        .optional()?;
    Ok(stored
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default())
}

pub fn set_settings(database: &Database, settings: &Settings) -> rusqlite::Result<()> {
    let json = serde_json::to_string(settings).expect("settings are plain data");
    database.connection().execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![SETTINGS, json],
    )?;
    Ok(())
}

/// Unit length, so that the cosine of two vectors is their dot product.
fn normalized(mut vector: Vec<f32>) -> Vec<f32> {
    let length = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
    if length > 0.0 {
        vector.iter_mut().for_each(|x| *x /= length);
    }
    vector
}

fn dot(one: &[f32], other: &[f32]) -> f32 {
    one.iter().zip(other).map(|(a, b)| a * b).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_off_until_turned_on_and_remembers() {
        let dir = tempfile::tempdir().unwrap();
        let database = Database::open_in(&dir);
        assert_eq!(settings(&database).unwrap(), Settings::default());

        let on = Settings {
            enabled: true,
            model: "qwen3-embedding:4b".into(),
        };
        set_settings(&database, &on).unwrap();
        set_settings(&database, &on).unwrap();

        assert_eq!(settings(&database).unwrap(), on);
    }

    #[test]
    fn measures_the_angle_between_vectors() {
        let one = normalized(vec![3.0, 4.0]);
        assert_eq!(one, [0.6, 0.8]);
        assert!((dot(&one, &normalized(vec![6.0, 8.0])) - 1.0).abs() < 1e-6);
        assert_eq!(dot(&one, &normalized(vec![-4.0, 3.0])), 0.0);
        assert_eq!(normalized(vec![0.0, 0.0]), [0.0, 0.0]);
    }
}
