//! The API credentials and where each account's session is kept.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::backend::Prompt;

/// The account a start opens.
pub const FIRST_ACCOUNT: &str = "main";
const EXTENSION: &str = "session";

/// One `api_id` and `api_hash` serve every account.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub folder: PathBuf,
}

/// Never prints the hash.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("api_id", &self.api_id)
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}

/// A name becomes a file name, so it may not reach outside the folder.
pub fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

impl Config {
    /// Takes `TG_ID` and `TG_HASH` through `lookup`, and asks for the ones
    /// that are not set. They come from <https://my.telegram.org>.
    pub fn load(
        lookup: impl Fn(&str) -> Option<String>,
        prompt: &mut impl Prompt,
        folder: PathBuf,
    ) -> Result<Self, String> {
        let set = |key: &str| lookup(key).filter(|value| !value.trim().is_empty());
        let api_id = match set("TG_ID") {
            Some(value) => value,
            None => prompt
                .line("api_id from my.telegram.org: ")
                .map_err(|error| error.to_string())?,
        };
        let api_id = api_id
            .trim()
            .parse::<i32>()
            .ok()
            .filter(|id| *id > 0)
            .ok_or("api_id must be a positive number")?;
        let api_hash = match set("TG_HASH") {
            Some(value) => value,
            None => prompt
                .secret("api_hash (stays hidden): ")
                .map_err(|error| error.to_string())?,
        };
        let api_hash = api_hash.trim().to_owned();
        if api_hash.is_empty() {
            return Err("api_hash is empty".to_owned());
        }
        Ok(Self {
            api_id,
            api_hash,
            folder,
        })
    }

    pub fn default_folder() -> Result<PathBuf, String> {
        let dirs = directories::ProjectDirs::from("me", "paolino", "sapa")
            .ok_or("no home folder for the session")?;
        let folder = dirs.data_local_dir().join("telegram");
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        Ok(folder)
    }

    pub fn session(&self, name: &str) -> PathBuf {
        self.folder.join(format!("{name}.{EXTENSION}"))
    }
}

/// The accounts that have a session file, by name.
pub fn accounts(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == EXTENSION)
            && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
            && valid_name(name)
        {
            names.push(name.to_owned());
        }
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Answers every question with the next of its answers.
    struct Answers(Vec<&'static str>);

    impl Prompt for Answers {
        fn line(&mut self, _: &str) -> std::io::Result<String> {
            if self.0.is_empty() {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            Ok(self.0.remove(0).to_owned())
        }

        fn secret(&mut self, question: &str) -> std::io::Result<String> {
            self.line(question)
        }
    }

    fn load(id: &str, hash: &str, answers: Vec<&'static str>) -> Result<Config, String> {
        Config::load(
            |key| match key {
                "TG_ID" => Some(id.to_owned()),
                "TG_HASH" => Some(hash.to_owned()),
                _ => None,
            },
            &mut Answers(answers),
            PathBuf::from("folder"),
        )
    }

    #[test]
    fn credentials_are_trimmed() {
        let config = load(" 12345 ", " abc ", vec![]).unwrap();
        assert_eq!((config.api_id, config.api_hash.as_str()), (12345, "abc"));
    }

    #[test]
    fn unset_credentials_are_asked_for() {
        let config = load("", " ", vec!["7\n", "typed\n"]).unwrap();
        assert_eq!((config.api_id, config.api_hash.as_str()), (7, "typed"));
    }

    #[test]
    fn wrong_or_missing_credentials_are_refused() {
        assert!(load("abc", "x", vec![]).is_err());
        assert!(load("-1", "x", vec![]).is_err());
        assert!(load("1", "", vec![" "]).is_err());
        assert!(load("", "x", vec![]).is_err());
    }

    #[test]
    fn debug_output_hides_the_hash() {
        let config = load("1", "very-secret", vec![]).unwrap();
        assert!(!format!("{config:?}").contains("very-secret"));
    }

    #[test]
    fn names_that_are_not_plain_file_names_are_refused() {
        assert!(valid_name("kerja-2"));
        for name in ["", "..", "a/b", "a\\b", "c:", "Kerja", "a b"] {
            assert!(!valid_name(name), "{name:?}");
        }
    }

    #[test]
    fn each_session_file_is_an_account() {
        let folder = std::env::temp_dir().join(format!("sapa-telegram-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for file in ["main.session", "kerja.session", "main.session-wal", "x.txt"] {
            std::fs::write(folder.join(file), []).unwrap();
        }
        let found = accounts(&folder).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found, ["kerja", "main"]);
    }
}
