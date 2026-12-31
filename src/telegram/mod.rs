//! Telegram accounts, beside and apart from WhatsApp.
//!
//! Nothing here touches a WhatsApp account, its archive or its link. The
//! window holds one [`Telegram`]; its network runs on a thread of its own,
//! started the first time the Telegram page is used.

mod store;
mod worker;

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::mpsc;

use crate::backend::Waker;

/// Where an account's folder keeps the name it is signed in under.
const NAME_FILE: &str = "name.txt";

/// The account the page opens first.
pub const FIRST_ACCOUNT: &str = "main";

/// What the page asks of the network. All of it comes from a person's click.
#[derive(Clone, PartialEq, Eq)]
pub enum Command {
    /// Opens an account, making it if it is new.
    Open(String),
    /// Gives up adding an account and goes back to another.
    Cancel {
        back: String,
    },
    /// Saves the `api_id` and `api_hash` and connects with them.
    Credentials {
        api_id: i32,
        api_hash: String,
    },
    /// Asks Telegram to send a login code.
    Phone(String),
    Code(String),
    Password(String),
    /// Back to typing the phone number.
    ChangeNumber,
    /// Back to the one-time `api_id` setup.
    ChangeCredentials,
    /// Signs the open account out and removes it from this computer.
    Logout,
    LoadChats,
    OpenChat(i64),
    Send {
        chat: i64,
        text: String,
    },
    /// Telegram said something changed. The only command no click sends.
    Refresh,
}

/// Never prints a hash, number, code, password or message.
impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Open(_) => "Open",
            Self::Cancel { .. } => "Cancel",
            Self::Logout => "Logout",
            Self::Credentials { .. } => "Credentials",
            Self::Phone(_) => "Phone",
            Self::Code(_) => "Code",
            Self::Password(_) => "Password",
            Self::ChangeNumber => "ChangeNumber",
            Self::ChangeCredentials => "ChangeCredentials",
            Self::LoadChats => "LoadChats",
            Self::OpenChat(_) => "OpenChat",
            Self::Send { .. } => "Send",
            Self::Refresh => "Refresh",
        })
    }
}

/// Where signing in stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Connecting,
    Credentials,
    Phone,
    Code,
    Password,
    Ready,
}

/// What a message is, as far as the page draws it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Text,
    Photo,
    Video,
    Gif,
    Voice,
    Audio,
    Document(String),
    /// With the emoji the sticker stands for.
    Sticker(String),
    Contact,
    Poll,
    Location,
    Other,
    /// Notices Telegram writes itself, about whoever sent them.
    Joined,
    Pinned,
    GroupUpdate,
}

impl Kind {
    /// Drawn as a line of its own, not as anyone's bubble.
    pub fn is_notice(&self) -> bool {
        matches!(self, Self::Joined | Self::Pinned | Self::GroupUpdate)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chat {
    pub id: i64,
    pub title: String,
    pub group: bool,
    pub unread: u32,
    /// The last message: when, whether ours, and what.
    pub date: i64,
    pub outgoing: bool,
    pub kind: Kind,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub id: i32,
    pub outgoing: bool,
    pub sender: i64,
    pub from: String,
    pub date: i64,
    pub kind: Kind,
    pub text: String,
    pub photo: Option<i64>,
}

/// A picture to fetch: a chat's or sender's, or one sent in a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Picture {
    Peer(i64),
    Photo(i64),
}

/// A fetched picture, with its size in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    pub path: PathBuf,
    pub size: (u32, u32),
}

enum Event {
    Stage(Stage),
    /// The signed-in account has a name to show.
    Named,
    /// The open account is gone and this one takes its place.
    Switched(String),
    Chats(Vec<Chat>),
    Messages {
        chat: i64,
        messages: Vec<Message>,
    },
    Picture {
        picture: Picture,
        fetched: Fetched,
    },
    SendFailed {
        chat: i64,
        text: String,
    },
    Failed(String),
    /// A command has been answered.
    Done,
}

/// What is typed into the sign-in fields.
#[derive(Default)]
pub struct Fields {
    pub api_id: String,
    pub api_hash: String,
    pub phone: String,
    pub code: String,
    pub password: String,
    pub draft: String,
    pub search: String,
    /// Whether logging out waits to be confirmed.
    pub leaving: bool,
}

#[derive(Default)]
pub struct Telegram {
    folder: PathBuf,
    link: Option<(worker::Handle, mpsc::Receiver<Event>)>,
    /// Set by the demo, which never reaches Telegram or the keyring.
    pub(crate) offline: bool,
    pub account: String,
    pub accounts: Vec<String>,
    /// The person each account is signed in as, once known.
    names: HashMap<String, String>,
    /// The account to go back to while another is being added.
    pub adding_from: Option<String>,
    pub stage: Stage,
    pub chats: Vec<Chat>,
    pub open_chat: Option<i64>,
    pub messages: Vec<Message>,
    pub pictures: HashMap<Picture, Fetched>,
    pub error: Option<String>,
    /// Commands not yet answered.
    pub busy: usize,
    pub fields: Fields,
}

/// A name becomes a folder name, so it may not reach outside ours.
pub fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// The number as Telegram wants it: `+`, country code, digits. A leading `0`
/// is Indonesia's trunk prefix when the interface is Indonesian.
pub fn normalize_phone(typed: &str, indonesian: bool) -> Option<String> {
    let typed = typed.trim();
    let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
    let digits = match digits.strip_prefix('0') {
        Some(rest) if indonesian && !typed.starts_with('+') => format!("62{rest}"),
        _ => digits,
    };
    (digits.len() >= 8 && digits.len() <= 15 && !digits.starts_with('0'))
        .then(|| format!("+{digits}"))
}

impl Telegram {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            account: FIRST_ACCOUNT.to_owned(),
            ..Self::default()
        }
    }

    pub fn started(&self) -> bool {
        self.offline || self.link.is_some()
    }

    fn list_accounts(&mut self) {
        let mut names: Vec<String> = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| valid_name(name))
            .collect();
        if !names.contains(&self.account) {
            names.push(self.account.clone());
        }
        names.sort();
        self.names = names
            .iter()
            .filter_map(|account| {
                let path = self.folder.join(account).join(NAME_FILE);
                let name = std::fs::read_to_string(path).ok()?;
                Some((account.clone(), name.trim().to_owned()))
            })
            .filter(|(_, name)| !name.is_empty())
            .collect();
        self.accounts = names;
    }

    /// What an account is called on screen.
    pub fn label<'a>(&'a self, account: &'a str) -> &'a str {
        self.names.get(account).map_or(account, String::as_str)
    }

    /// The folder name of one more account.
    pub fn next_account(&self) -> String {
        (2..)
            .map(|number| format!("akun-{number}"))
            .find(|name| !self.accounts.contains(name))
            .unwrap_or_else(|| FIRST_ACCOUNT.to_owned())
    }

    pub fn send(&mut self, command: Command, waker: &Waker) {
        if self.offline {
            return;
        }
        if self.link.is_none() {
            let (events, received) = mpsc::channel();
            match worker::spawn(self.folder.clone(), events, waker.clone()) {
                Ok(handle) => self.link = Some((handle, received)),
                Err(error) => {
                    self.error = Some(error.to_string());
                    return;
                }
            }
        }
        match &command {
            Command::Open(name) | Command::Cancel { back: name } => {
                if !valid_name(name) {
                    self.error = Some("a-z, 0-9, - _".to_owned());
                    return;
                }
                // A name not seen before is an account being added.
                self.adding_from = (!self.accounts.is_empty() && !self.accounts.contains(name))
                    .then(|| self.account.clone());
                let left = std::mem::replace(&mut self.account, name.clone());
                self.stage = Stage::Connecting;
                self.chats.clear();
                self.messages.clear();
                self.open_chat = None;
                self.pictures.clear();
                self.fields = Fields::default();
                self.list_accounts();
                if let Command::Cancel { .. } = command {
                    self.accounts.retain(|account| *account != left);
                }
            }
            Command::OpenChat(chat) if self.open_chat != Some(*chat) => {
                self.open_chat = Some(*chat);
                self.messages.clear();
                // A draft stays with the chat it was written for.
                self.fields.draft.clear();
            }
            _ => {}
        }
        self.error = None;
        if let Some((handle, _)) = &self.link
            && handle.send(command)
        {
            self.busy += 1;
        }
    }

    /// Takes in what the network answered.
    pub fn poll(&mut self) {
        let Some((_, events)) = &self.link else {
            return;
        };
        let events: Vec<Event> = events.try_iter().collect();
        for event in events {
            self.apply(event);
        }
    }

    fn apply(&mut self, event: Event) {
        match event {
            Event::Stage(stage) => {
                self.stage = stage;
                if stage == Stage::Ready {
                    // Nothing typed to sign in is kept once signed in.
                    let draft = std::mem::take(&mut self.fields.draft);
                    self.fields = Fields {
                        draft,
                        ..Fields::default()
                    };
                    self.adding_from = None;
                    self.list_accounts();
                }
            }
            Event::Named => self.list_accounts(),
            Event::Switched(account) => {
                self.account = account;
                self.stage = Stage::Connecting;
                self.chats.clear();
                self.messages.clear();
                self.pictures.clear();
                self.open_chat = None;
                self.adding_from = None;
                self.fields = Fields::default();
                self.list_accounts();
            }
            Event::Chats(chats) => self.chats = chats,
            Event::Messages { chat, messages } => {
                if self.open_chat == Some(chat) {
                    self.messages = messages;
                }
            }
            Event::Picture { picture, fetched } => {
                self.pictures.insert(picture, fetched);
            }
            Event::SendFailed { chat, text } => {
                if self.open_chat == Some(chat) && self.fields.draft.is_empty() {
                    self.fields.draft = text;
                }
            }
            Event::Failed(error) => self.error = Some(error),
            Event::Done => self.busy = self.busy.saturating_sub(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_carries_nothing_typed() {
        let commands = [
            Command::Credentials {
                api_id: 424242,
                api_hash: "secret".into(),
            },
            Command::Password("secret".into()),
            Command::Send {
                chat: 424242,
                text: "secret".into(),
            },
        ];
        let printed = format!("{commands:?}");
        assert!(!printed.contains("secret") && !printed.contains("424242"));
    }

    #[test]
    fn phone_numbers_are_put_in_international_form() {
        let international = Some("+6281234567890".to_owned());
        assert_eq!(normalize_phone("+62 812-3456-7890", false), international);
        assert_eq!(normalize_phone("0812 3456 7890", true), international);
        assert_eq!(normalize_phone("62 812 3456 7890", true), international);
        assert_eq!(normalize_phone("0812 3456 7890", false), None);
        assert_eq!(normalize_phone("123", true), None);
    }

    #[test]
    fn an_added_account_takes_the_first_free_number() {
        let telegram = Telegram {
            accounts: vec!["akun-2".into(), "main".into()],
            ..Telegram::default()
        };
        assert_eq!(telegram.next_account(), "akun-3");
        assert_eq!(telegram.label("main"), "main");
    }

    #[test]
    fn logging_out_leaves_nothing_of_the_account_on_screen() {
        let mut telegram = Telegram {
            account: "akun-2".into(),
            open_chat: Some(1),
            chats: vec![Chat::default()],
            messages: vec![Message::default()],
            ..Telegram::default()
        };
        telegram.apply(Event::Switched("main".into()));
        assert_eq!(telegram.account, "main");
        assert_eq!(telegram.open_chat, None);
        assert!(telegram.chats.is_empty() && telegram.messages.is_empty());
    }

    #[test]
    fn names_that_reach_outside_the_folder_are_refused() {
        assert!(valid_name("kerja-2"));
        for name in ["", "..", "a/b", "a\\b", "c:", "Kerja"] {
            assert!(!valid_name(name), "{name:?}");
        }
    }

    #[test]
    fn messages_of_a_chat_left_behind_are_dropped() {
        let mut telegram = Telegram {
            open_chat: Some(1),
            ..Telegram::default()
        };
        telegram.apply(Event::Messages {
            chat: 2,
            messages: vec![Message::default()],
        });
        assert!(telegram.messages.is_empty());
    }

    #[test]
    fn a_failed_send_gives_the_text_back_to_its_own_chat_only() {
        let mut telegram = Telegram {
            open_chat: Some(1),
            ..Telegram::default()
        };
        telegram.apply(Event::SendFailed {
            chat: 2,
            text: "for two".into(),
        });
        assert!(telegram.fields.draft.is_empty());
        telegram.apply(Event::SendFailed {
            chat: 1,
            text: "for one".into(),
        });
        assert_eq!(telegram.fields.draft, "for one");
    }
}
