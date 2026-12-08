#![forbid(unsafe_code)]
//! SigmaOS-arangodb: ArangoDB database model.
//!
//! Real implementation: databases, collections, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Database {
    pub id: String,
    pub name: String,
    pub replication: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    pub id: String,
    pub database_id: String,
    pub shard_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArangodbError {
    EmptyDatabaseName,
    DuplicateDatabase(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ArangodbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDatabaseName => write!(f, "database name must not be empty"),
            Self::DuplicateDatabase(id) => write!(f, "duplicate database {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ArangodbError {}

pub struct Arangodb {
    pub name: String,
    databases: BTreeMap<String, Database>,
    collections: BTreeMap<String, Collection>,
}

impl Arangodb {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            databases: BTreeMap::new(),
            collections: BTreeMap::new(),
        }
    }

    pub fn add_database(&mut self, d: Database) -> Result<(), ArangodbError> {
        if d.name.trim().is_empty() {
            return Err(ArangodbError::EmptyDatabaseName);
        }
        let id = d.id.clone();
        if self.databases.contains_key(&id) {
            return Err(ArangodbError::DuplicateDatabase(id.clone()));
        }
        self.databases.insert(id, d);
        Ok(())
    }

    pub fn database_count(&self) -> usize {
        self.databases.len()
    }

    pub fn get_database(&self, id: &str) -> Option<&Database> {
        self.databases.get(id)
    }

    pub fn add_collection(&mut self, c: Collection) {
        self.collections.insert(c.id.clone(), c);
    }

    pub fn get_collection(&self, id: &str) -> Option<&Collection> {
        self.collections.get(id)
    }
    /// Iterate all database entries in id-sorted order.
    pub fn database_items(&self) -> impl Iterator<Item = &Database> {
        self.databases.values()
    }
    /// Iterate all collection entries in id-sorted order.
    pub fn collection_items(&self) -> impl Iterator<Item = &Collection> {
        self.collections.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.databases.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.replication)].join("\t")
            ));
        }
        for e in self.collections.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.database_id), flat(&e.shard_key)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ArangodbError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ArangodbError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ArangodbError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_database(Database {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        replication: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_collection(Collection {
                        id: v[0].to_string(),
                        database_id: v[1].to_string(),
                        shard_key: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Arangodb::new("Arangodb");
        assert_eq!(a.name, "Arangodb");
        assert_eq!(a.database_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Arangodb::new("Arangodb");
        let db = Database {
            id: "d1".into(),
            name: "mydb".into(),
            replication: "3".into(),
        };
        a.add_database(db).unwrap();
        assert_eq!(a.database_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Arangodb::new("Arangodb");
        let db = Database {
            id: "x".into(),
            name: "".into(),
            replication: "x".into(),
        };
        assert!(a.add_database(db).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Arangodb::new("Arangodb");
        let db = Database {
            id: "x".into(),
            name: "X".into(),
            replication: "x".into(),
        };
        a.add_database(db).unwrap();
        let db2 = Database {
            id: "x".into(),
            name: "X".into(),
            replication: "x".into(),
        };
        assert!(a.add_database(db2).is_err());
    }
}
