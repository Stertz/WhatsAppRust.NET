//! The names of the people the account knows. The library reports them as they arrive but keeps none, so the bridge
//! writes each change at the end of a file: nothing is lost when the process is stopped.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// The names of one person. In a change, a field that is absent stays as it was.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Names {
    pub jid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_name: Option<String>,
}

impl Names {
    pub fn of(jid: impl Into<String>) -> Self {
        Self { jid: jid.into(), ..Self::default() }
    }

    fn take(&mut self, change: &Names) -> bool {
        let mut changed = false;
        for (field, value) in [
            (&mut self.first_name, &change.first_name),
            (&mut self.full_name, &change.full_name),
            (&mut self.push_name, &change.push_name),
            (&mut self.business_name, &change.business_name),
        ] {
            if value.is_some() && field != value {
                field.clone_from(value);
                changed = true;
            }
        }
        changed
    }
}

pub struct Directory {
    state: Mutex<(BTreeMap<String, Names>, File)>,
}

impl Directory {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut people = BTreeMap::new();
        match File::open(path) {
            Ok(file) => {
                for line in BufReader::new(file).split(b'\n') {
                    // The last line is cut when the process stopped while writing it.
                    if let Ok(change) = serde_json::from_slice::<Names>(&line?) {
                        merge(&mut people, &change);
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        // Rewritten with one line per person, so the file does not grow with every session.
        let fresh = PathBuf::from(format!("{}.new", path.display()));
        let mut file = File::create(&fresh)?;
        for names in people.values() {
            write(&mut file, names)?;
        }
        file.sync_all()?;
        drop(file);
        std::fs::rename(&fresh, path)?;
        let file = OpenOptions::new().append(true).open(path)?;
        Ok(Self { state: Mutex::new((people, file)) })
    }

    /// Keeps what changed and says whether anything did.
    pub fn save(&self, changes: impl IntoIterator<Item = Names>) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let (people, file) = &mut *state;
        let mut changed = false;
        for change in changes {
            if !change.jid.is_empty() && merge(people, &change) {
                changed = true;
                if let Err(error) = write(file, &change) {
                    log::warn!("A name was not written to the directory: {error}");
                }
            }
        }
        changed
    }

    pub fn all(&self) -> Vec<Names> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).0.values().cloned().collect()
    }
}

fn merge(people: &mut BTreeMap<String, Names>, change: &Names) -> bool {
    people.entry(change.jid.clone()).or_insert_with(|| Names::of(change.jid.clone())).take(change)
}

fn write(file: &mut File, names: &Names) -> io::Result<()> {
    let mut line = serde_json::to_vec(names)?;
    line.push(b'\n');
    file.write_all(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("whatsapp-bridge-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn names_survive_a_restart_even_with_a_cut_line() {
        let folder = folder("names");
        let path = folder.join("names.jsonl");
        let directory = Directory::open(&path).unwrap();
        assert!(directory.save([Names { full_name: Some("Ana Souza".into()), ..Names::of("1@s.whatsapp.net") }]));
        assert!(directory.save([Names { push_name: Some("Ana".into()), ..Names::of("1@s.whatsapp.net") }]));
        assert!(!directory.save([Names { push_name: Some("Ana".into()), ..Names::of("1@s.whatsapp.net") }]));
        drop(directory);
        OpenOptions::new().append(true).open(&path).unwrap().write_all(b"{\"jid\":\"2@s.wh").unwrap();

        let people = Directory::open(&path).unwrap().all();
        assert_eq!(people.len(), 1);
        assert_eq!(people[0].full_name.as_deref(), Some("Ana Souza"));
        assert_eq!(people[0].push_name.as_deref(), Some("Ana"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_removed_contact_loses_the_saved_name_and_keeps_the_chosen_one() {
        let folder = folder("removed");
        let directory = Directory::open(&folder.join("names.jsonl")).unwrap();
        directory.save([Names {
            full_name: Some("Ana Souza".into()),
            push_name: Some("Ana".into()),
            ..Names::of("1@s.whatsapp.net")
        }]);
        directory.save([Names {
            full_name: Some(String::new()),
            first_name: Some(String::new()),
            ..Names::of("1@s.whatsapp.net")
        }]);
        let ana = directory.all().remove(0);
        assert_eq!((ana.full_name.as_deref(), ana.push_name.as_deref()), (Some(""), Some("Ana")));
        drop(directory);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
