//! What can be asked of a signed-in account, and the lines that ask it.

use crate::config::valid_name;

/// A chat is named by its number in the last list shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Accounts,
    Add { name: String },
    Use { name: String },
    Chats,
    History { chat: usize, limit: usize },
    Send { chat: usize, text: String },
    Help,
    Quit,
}

pub const HELP: &str = "accounts             list the accounts on this computer
add <name>           sign in to another account
use <name>           switch to an account
chats                list recent chats
read <n> [count]     show the last messages of chat n
send <n> <text>      send text to chat n
help                 this list
quit                 leave";

const DEFAULT_HISTORY: usize = 20;
const MAX_HISTORY: usize = 100;

fn chat_number(word: Option<&str>) -> Result<usize, String> {
    word.and_then(|word| word.parse().ok())
        .filter(|number| *number > 0)
        .ok_or_else(|| "give the chat's number from `chats`".to_owned())
}

fn account_name(word: &str) -> Result<String, String> {
    let name = word.trim();
    if valid_name(name) {
        Ok(name.to_owned())
    } else {
        Err("name the account with a-z, 0-9, - or _".to_owned())
    }
}

pub fn parse(line: &str) -> Result<Command, String> {
    let line = line.trim();
    let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let rest = rest.trim_start();
    match verb {
        "accounts" => Ok(Command::Accounts),
        "add" => Ok(Command::Add {
            name: account_name(rest)?,
        }),
        "use" => Ok(Command::Use {
            name: account_name(rest)?,
        }),
        "chats" => Ok(Command::Chats),
        "help" => Ok(Command::Help),
        "quit" => Ok(Command::Quit),
        "read" => {
            let mut words = rest.split_whitespace();
            let chat = chat_number(words.next())?;
            let limit = match words.next() {
                Some(word) => word.parse().map_err(|_| "the count must be a number")?,
                None => DEFAULT_HISTORY,
            };
            Ok(Command::History {
                chat,
                limit: limit.clamp(1, MAX_HISTORY),
            })
        }
        "send" => {
            let (number, text) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            let chat = chat_number(Some(number))?;
            let text = text.trim();
            if text.is_empty() {
                return Err("there is nothing to send".to_owned());
            }
            Ok(Command::Send {
                chat,
                text: text.to_owned(),
            })
        }
        _ => Err("unknown command, type `help`".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_read_from_lines() {
        assert_eq!(parse(" chats "), Ok(Command::Chats));
        assert_eq!(parse("quit"), Ok(Command::Quit));
        assert_eq!(parse("read 2"), Ok(Command::History { chat: 2, limit: 20 }));
        assert_eq!(
            parse("read 2 500"),
            Ok(Command::History {
                chat: 2,
                limit: 100
            })
        );
        assert_eq!(
            parse("send 1  halo  dunia"),
            Ok(Command::Send {
                chat: 1,
                text: "halo  dunia".to_owned()
            })
        );
    }

    #[test]
    fn accounts_are_added_and_picked_by_name() {
        let name = || "kerja".to_owned();
        assert_eq!(parse("accounts"), Ok(Command::Accounts));
        assert_eq!(parse("add kerja"), Ok(Command::Add { name: name() }));
        assert_eq!(parse("use  kerja "), Ok(Command::Use { name: name() }));
        for line in ["add", "use", "add ../x", "add two words"] {
            assert!(parse(line).is_err(), "{line:?}");
        }
    }

    #[test]
    fn incomplete_lines_are_refused() {
        for line in [
            "", "read", "read 0", "read x", "read 1 x", "send 1", "send hi", "nope",
        ] {
            assert!(parse(line).is_err(), "{line:?}");
        }
    }
}
