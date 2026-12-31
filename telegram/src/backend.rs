//! The connection to Telegram, through grammers.

use std::sync::Arc;

use grammers_client::{Client, SignInError};
use grammers_mtsender::SenderPool;
use grammers_session::storages::SqliteSession;
use grammers_session::types::PeerRef;

use crate::config::Config;

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// What signing in has to ask the person.
pub trait Prompt {
    fn line(&mut self, question: &str) -> std::io::Result<String>;
    /// As `line`, without showing what is typed.
    fn secret(&mut self, question: &str) -> std::io::Result<String>;
}

pub struct ChatSummary {
    pub title: String,
}

pub struct MessageLine {
    pub from: String,
    pub text: String,
}

pub struct Backend {
    client: Client,
    api_hash: String,
    /// The chats of the last list, in the order shown.
    chats: Vec<(String, PeerRef)>,
}

impl Backend {
    /// Opens one account's session and starts the network task.
    pub async fn connect(config: &Config, account: &str) -> Result<Self, Error> {
        let session = Arc::new(SqliteSession::open(config.session(account)).await?);
        let SenderPool { runner, handle, .. } = SenderPool::new(session, config.api_id);
        let client = Client::new(handle);
        tokio::spawn(runner.run());
        Ok(Self {
            client,
            api_hash: config.api_hash.clone(),
            chats: Vec::new(),
        })
    }

    /// Signs in with a phone number, the code Telegram sends and, where the
    /// account has one, its password. Does nothing when already signed in.
    pub async fn sign_in(&self, prompt: &mut impl Prompt) -> Result<(), Error> {
        if self.client.is_authorized().await? {
            return Ok(());
        }
        let phone = prompt.line("Phone number, with country code: ")?;
        let token = self
            .client
            .request_login_code(phone.trim(), &self.api_hash)
            .await?;
        let code = prompt.line("Code Telegram sent: ")?;
        match self.client.sign_in(&token, code.trim()).await {
            Ok(_) => Ok(()),
            Err(SignInError::PasswordRequired(token)) => {
                let password = prompt.secret("Two-step verification password: ")?;
                self.client.check_password(token, password.trim()).await?;
                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    }

    pub async fn chats(&mut self, limit: usize) -> Result<Vec<ChatSummary>, Error> {
        let mut dialogs = self.client.iter_dialogs();
        self.chats.clear();
        while self.chats.len() < limit {
            let Some(dialog) = dialogs.next().await? else {
                break;
            };
            let title = dialog.peer().name().unwrap_or("(no name)").to_owned();
            self.chats.push((title, dialog.peer_ref()));
        }
        Ok(self
            .chats
            .iter()
            .map(|(title, _)| ChatSummary {
                title: title.clone(),
            })
            .collect())
    }

    fn chat(&self, number: usize) -> Result<PeerRef, Error> {
        number
            .checked_sub(1)
            .and_then(|index| self.chats.get(index))
            .map(|(_, peer)| *peer)
            .ok_or_else(|| "no such chat, run `chats` first".into())
    }

    /// The last `limit` messages of a chat, oldest first.
    pub async fn history(&self, chat: usize, limit: usize) -> Result<Vec<MessageLine>, Error> {
        let mut messages = self.client.iter_messages(self.chat(chat)?).limit(limit);
        let mut lines = Vec::new();
        while let Some(message) = messages.next().await? {
            let from = if message.outgoing() {
                "me".to_owned()
            } else {
                message
                    .sender()
                    .or_else(|| message.peer())
                    .and_then(|peer| peer.name())
                    .unwrap_or("?")
                    .to_owned()
            };
            let text = match message.text() {
                "" => "[not text]".to_owned(),
                text => text.to_owned(),
            };
            lines.push(MessageLine { from, text });
        }
        lines.reverse();
        Ok(lines)
    }

    /// Sends what the person typed, to the chat they picked.
    pub async fn send(&self, chat: usize, text: &str) -> Result<(), Error> {
        self.client.send_message(self.chat(chat)?, text).await?;
        Ok(())
    }
}
