//! The network side, on a thread of its own with its own runtime.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use grammers_client::client::{LoginToken, PasswordToken};
use grammers_client::media::{Downloadable, Media, Photo};
use grammers_client::message::Message as Raw;
use grammers_client::peer::Peer;
use grammers_client::tl;
use grammers_client::{Client, SignInError};
use grammers_mtsender::SenderPool;
use grammers_session::types::PeerRef;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::JoinHandle;

use super::store::Store;
use super::{Chat, Command, Event, Fetched, Kind, Message, Picture, Stage};
use crate::backend::Waker;

const CHAT_LIMIT: usize = 60;
/// The least time between two looks at Telegram after it reports a change.
const SETTLE: Duration = Duration::from_secs(4);
const HISTORY_LIMIT: usize = 50;
const PATIENCE: Duration = Duration::from_secs(40);

type Error = Box<dyn std::error::Error + Send + Sync>;

pub(super) struct Handle(UnboundedSender<Command>);

impl Handle {
    pub(super) fn send(&self, command: Command) -> bool {
        self.0.send(command).is_ok()
    }
}

pub(super) fn spawn(
    folder: PathBuf,
    events: Sender<Event>,
    waker: Waker,
) -> std::io::Result<Handle> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (commands, received) = unbounded_channel();
    let myself = commands.clone();
    std::thread::Builder::new()
        .name("telegram".to_owned())
        .spawn(move || {
            let worker = Worker {
                folder,
                events,
                waker,
                session: None,
                created: None,
                myself,
            };
            runtime.block_on(worker.run(received));
        })?;
    Ok(Handle(commands))
}

/// The open account.
struct Session {
    account: String,
    store: Arc<Store>,
    online: Option<Online>,
}

struct Online {
    client: Client,
    runner: JoinHandle<()>,
    api_hash: String,
    login: Option<LoginToken>,
    password: Option<PasswordToken>,
    peers: HashMap<i64, PeerRef>,
    signed_in: bool,
    open_chat: Option<i64>,
    listener: JoinHandle<()>,
    /// Fetching the pictures of the last chat list and the last chat.
    avatars: Option<JoinHandle<()>>,
    photos: Option<JoinHandle<()>>,
}

impl Drop for Online {
    fn drop(&mut self) {
        self.runner.abort();
        self.listener.abort();
        for task in [&self.avatars, &self.photos].into_iter().flatten() {
            task.abort();
        }
    }
}

struct Worker {
    folder: PathBuf,
    events: Sender<Event>,
    waker: Waker,
    session: Option<Session>,
    /// An account made in this run that has not signed in yet.
    created: Option<String>,
    /// Where the listener asks for a fresh look.
    myself: UnboundedSender<Command>,
}

/// Sapa's own `api_id` and `api_hash`, when the build was given them, so
/// signing in starts at the phone number. The repository carries none.
fn built_in() -> Option<(i32, String)> {
    let id = option_env!("SAPA_TG_ID")?.parse().ok()?;
    let hash = option_env!("SAPA_TG_HASH")?;
    Some((id, hash.to_owned()))
}

/// What a picture task needs to report back.
#[derive(Clone)]
struct Fetcher {
    client: Client,
    cache: PathBuf,
    events: Sender<Event>,
    waker: Waker,
}

impl Fetcher {
    /// Downloads once, keeping the file for the next run.
    async fn fetch(&self, picture: Picture, what: &impl Downloadable) -> Option<()> {
        let name = match picture {
            Picture::Peer(id) => format!("peer{id}.jpg"),
            Picture::Photo(id) => format!("photo{id}.jpg"),
        };
        let path = self.cache.join(name);
        if !path.is_file() {
            let mut bytes = Vec::new();
            let mut parts = self.client.iter_download(what);
            while let Some(part) = patiently(parts.next()).await.ok()? {
                bytes.extend(part);
            }
            write_whole(&path, &bytes).ok()?;
        }
        let size = image::image_dimensions(&path).ok()?;
        let fetched = Fetched { path, size };
        self.events.send(Event::Picture { picture, fetched }).ok()?;
        self.waker.wake();
        Some(())
    }

    async fn avatars(self, peers: Vec<(i64, Peer)>) {
        for (id, peer) in peers {
            if let Ok(Some(photo)) = patiently(peer.photo(false)).await {
                self.fetch(Picture::Peer(id), &photo).await;
            }
        }
    }

    async fn photos(self, photos: Vec<(i64, Photo)>) {
        // Newest first: that is what is on screen.
        for (id, photo) in photos.into_iter().rev() {
            self.fetch(Picture::Photo(id), &photo).await;
        }
    }
}

/// Never leaves a half-written picture under its final name.
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("part");
    std::fs::write(&part, bytes)?;
    std::fs::rename(part, path)
}

/// What a message is, and the words that go with it.
fn describe(message: &Raw) -> (Kind, String) {
    use tl::enums::MessageAction as Action;
    if let Some(action) = message.action() {
        let kind = match action {
            Action::ChatAddUser(_) | Action::ChatJoinedByLink(_) | Action::ChatJoinedByRequest => {
                Kind::Joined
            }
            Action::PinMessage => Kind::Pinned,
            _ => Kind::GroupUpdate,
        };
        return (kind, String::new());
    }
    let text = message.text().to_owned();
    let kind = match message.media() {
        None if text.is_empty() => Kind::Other,
        None | Some(Media::WebPage(_)) => Kind::Text,
        Some(Media::Photo(_)) => Kind::Photo,
        Some(Media::Sticker(sticker)) => Kind::Sticker(sticker.emoji().to_owned()),
        Some(Media::Document(document)) => match document.mime_type().unwrap_or_default() {
            "image/gif" => Kind::Gif,
            "audio/ogg" => Kind::Voice,
            mime if mime.starts_with("video/") => Kind::Video,
            mime if mime.starts_with("audio/") => Kind::Audio,
            _ => Kind::Document(document.name().unwrap_or_default().to_owned()),
        },
        Some(Media::Contact(_)) => Kind::Contact,
        Some(Media::Poll(_)) => Kind::Poll,
        Some(Media::Geo(_) | Media::GeoLive(_) | Media::Venue(_)) => Kind::Location,
        Some(_) => Kind::Other,
    };
    (kind, text)
}

async fn patiently<T, E: Into<Error>>(
    work: impl Future<Output = Result<T, E>>,
) -> Result<T, Error> {
    tokio::time::timeout(PATIENCE, work)
        .await
        .map_err(|_| Error::from("Telegram did not answer in time"))?
        .map_err(Into::into)
}

impl Worker {
    fn emit(&self, event: Event) {
        if self.events.send(event).is_ok() {
            self.waker.wake();
        }
    }

    async fn run(mut self, mut commands: UnboundedReceiver<Command>) {
        while let Some(command) = commands.recv().await {
            // Nothing waits on a refresh, so it answers and fails quietly.
            if command == Command::Refresh {
                let _ = self.refresh().await;
                continue;
            }
            if let Err(error) = self.handle(command).await {
                self.emit(Event::Failed(error.to_string()));
            }
            self.emit(Event::Done);
        }
    }

    async fn handle(&mut self, command: Command) -> Result<(), Error> {
        match command {
            Command::Cancel { back } => {
                self.discard_unfinished().await;
                Box::pin(self.handle(Command::Open(back))).await
            }
            Command::Logout => {
                let account = self
                    .session
                    .as_ref()
                    .map(|open| open.account.clone())
                    .ok_or("no account is open")?;
                // Telegram ends the session first: a failure keeps everything.
                let online = self.online()?;
                patiently(online.client.sign_out()).await?;
                let next = self.remaining(&account);
                let removed = self.forget(&account).await;
                self.emit(Event::Switched(next.clone()));
                Box::pin(self.handle(Command::Open(next))).await?;
                removed
            }
            Command::Open(account) => {
                self.session = None;
                if !self.folder.join(&account).exists() {
                    self.created = Some(account.clone());
                }
                let path = self.folder.join(&account).join("session.db");
                let store = Arc::new(Store::open(&path)?);
                let credentials = match store.credentials()?.or_else(built_in) {
                    Some(found) => Some(found),
                    None => self.shared_credentials()?,
                };
                self.session = Some(Session {
                    account,
                    store,
                    online: None,
                });
                match credentials {
                    Some((api_id, api_hash)) => self.connect(api_id, api_hash).await,
                    None => {
                        self.emit(Event::Stage(Stage::Credentials));
                        Ok(())
                    }
                }
            }
            Command::Credentials { api_id, api_hash } => {
                let session = self.session.as_ref().ok_or("no account is open")?;
                session.store.set_credentials(api_id, &api_hash)?;
                self.connect(api_id, api_hash).await
            }
            Command::ChangeNumber => {
                self.emit(Event::Stage(Stage::Phone));
                Ok(())
            }
            Command::ChangeCredentials => {
                self.emit(Event::Stage(Stage::Credentials));
                Ok(())
            }
            Command::Phone(phone) => {
                let online = self.online()?;
                let token =
                    match patiently(online.client.request_login_code(&phone, &online.api_hash))
                        .await
                    {
                        Ok(token) => token,
                        Err(error) => {
                            if error.to_string().contains("API_ID") {
                                self.emit(Event::Stage(Stage::Credentials));
                            }
                            return Err(error);
                        }
                    };
                online.login = Some(token);
                self.emit(Event::Stage(Stage::Code));
                Ok(())
            }
            Command::Code(code) => {
                let online = self.online()?;
                let token = online.login.as_ref().ok_or("ask for a code first")?;
                let signed = tokio::time::timeout(PATIENCE, online.client.sign_in(token, &code))
                    .await
                    .map_err(|_| "Telegram did not answer in time")?;
                match signed {
                    Ok(_) => self.ready().await,
                    Err(SignInError::PasswordRequired(token)) => {
                        online.password = Some(token);
                        self.emit(Event::Stage(Stage::Password));
                        Ok(())
                    }
                    Err(error) => Err(error.into()),
                }
            }
            Command::Password(password) => {
                let online = self.online()?;
                let token = online.password.take().ok_or("sign in again")?;
                let checked = tokio::time::timeout(
                    PATIENCE,
                    online.client.check_password(token, password.trim()),
                )
                .await
                .map_err(|_| "Telegram did not answer in time")?;
                match checked {
                    Ok(_) => self.ready().await,
                    Err(SignInError::InvalidPassword(token)) => {
                        online.password = Some(token);
                        Err("wrong password".into())
                    }
                    Err(error) => {
                        self.emit(Event::Stage(Stage::Phone));
                        Err(error.into())
                    }
                }
            }
            Command::LoadChats => self.load_chats().await,
            Command::OpenChat(chat) => {
                self.online()?.open_chat = Some(chat);
                self.load_messages(chat).await
            }
            Command::Refresh => self.refresh().await,
            Command::Send { chat, text } => {
                let sent = async {
                    let online = self.online()?;
                    let peer = *online.peers.get(&chat).ok_or("that chat is gone")?;
                    patiently(online.client.send_message(peer, text.as_str())).await?;
                    Ok::<_, Error>(())
                }
                .await;
                if let Err(error) = sent {
                    self.emit(Event::SendFailed { chat, text });
                    return Err(error);
                }
                self.load_messages(chat).await
            }
        }
    }

    /// Removes the folder and key of an account that was never signed in.
    async fn discard_unfinished(&mut self) {
        if let Some(account) = self.created.take() {
            let _ = self.forget(&account).await;
        }
    }

    /// Closes the open session and removes an account from this computer.
    async fn forget(&mut self, account: &str) -> Result<(), Error> {
        if let Some(mut online) = self.session.as_mut().and_then(|open| open.online.take()) {
            // Windows removes the database only once every task has let go.
            online.runner.abort();
            online.listener.abort();
            let _ = (&mut online.runner).await;
            let _ = (&mut online.listener).await;
            for mut task in [online.avatars.take(), online.photos.take()]
                .into_iter()
                .flatten()
            {
                task.abort();
                let _ = (&mut task).await;
            }
        }
        self.session = None;
        let folder = self.folder.join(account);
        let identity = crate::archive::archive_key_identity(&folder.join("session.db"));
        std::fs::remove_dir_all(&folder)?;
        if let Ok(identity) = identity {
            crate::archive::forget_archive_key(&identity)?;
        }
        Ok(())
    }

    /// The account to show once `gone` is: the first left, or a fresh one.
    fn remaining(&self, gone: &str) -> String {
        let mut names: Vec<String> = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().join("session.db").is_file())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name != gone && super::valid_name(name))
            .collect();
        names.sort();
        names
            .into_iter()
            .next()
            .unwrap_or_else(|| super::FIRST_ACCOUNT.to_owned())
    }

    /// Keeps who this account is, to show in the account list.
    async fn remember_name(&mut self) {
        let Some(account) = self.session.as_ref().map(|session| session.account.clone()) else {
            return;
        };
        let Ok(online) = self.online() else {
            return;
        };
        let Ok(me) = patiently(online.client.get_me()).await else {
            return;
        };
        let name = me.first_name().unwrap_or_default();
        let path = self.folder.join(account).join("name.txt");
        if !name.is_empty() && std::fs::write(path, name).is_ok() {
            self.emit(Event::Named);
        }
    }

    async fn refresh(&mut self) -> Result<(), Error> {
        let online = self.online()?;
        if !online.signed_in {
            return Ok(());
        }
        let open = online.open_chat;
        self.load_chats().await?;
        match open {
            Some(chat) => self.load_messages(chat).await,
            None => Ok(()),
        }
    }

    fn fetcher(&mut self) -> Option<Fetcher> {
        let cache = self
            .folder
            .join(&self.session.as_ref()?.account)
            .join("cache");
        let events = self.events.clone();
        let waker = self.waker.clone();
        let client = self.online().ok()?.client.clone();
        Some(Fetcher {
            client,
            cache,
            events,
            waker,
        })
    }

    /// The setup typed for another account serves this one too.
    fn shared_credentials(&self) -> Result<Option<(i32, String)>, Error> {
        for entry in std::fs::read_dir(&self.folder)?.flatten() {
            let path = entry.path().join("session.db");
            if path.is_file()
                && let Ok(Some(found)) = Store::open(&path).map(|store| store.credentials().ok())
                && found.is_some()
            {
                return Ok(found);
            }
        }
        Ok(None)
    }

    fn online(&mut self) -> Result<&mut Online, Error> {
        self.session
            .as_mut()
            .and_then(|session| session.online.as_mut())
            .ok_or_else(|| "not connected".into())
    }

    async fn connect(&mut self, api_id: i32, api_hash: String) -> Result<(), Error> {
        let session = self.session.as_mut().ok_or("no account is open")?;
        let SenderPool {
            runner,
            handle,
            mut updates,
        } = SenderPool::new(Arc::clone(&session.store), api_id);
        let myself = self.myself.clone();
        let listener = tokio::spawn(async move {
            while updates.recv().await.is_some() {
                // A busy group reports many changes a second.
                tokio::time::sleep(SETTLE).await;
                while updates.try_recv().is_ok() {}
                if myself.send(Command::Refresh).is_err() {
                    break;
                }
            }
        });
        let client = Client::new(handle);
        let runner = tokio::spawn(runner.run());
        let online = session.online.insert(Online {
            client,
            runner,
            api_hash,
            login: None,
            password: None,
            peers: HashMap::new(),
            signed_in: false,
            open_chat: None,
            listener,
            avatars: None,
            photos: None,
        });
        match patiently(online.client.is_authorized()).await {
            Ok(true) => self.ready().await,
            Ok(false) => {
                self.emit(Event::Stage(Stage::Phone));
                Ok(())
            }
            // The page offers to try again, or to redo the setup.
            Err(error) => Err(error),
        }
    }

    async fn ready(&mut self) -> Result<(), Error> {
        self.online()?.signed_in = true;
        self.created = None;
        self.remember_name().await;
        self.emit(Event::Stage(Stage::Ready));
        self.load_chats().await
    }

    async fn load_chats(&mut self) -> Result<(), Error> {
        let online = self.online()?;
        let mut dialogs = online.client.iter_dialogs();
        let mut chats = Vec::new();
        let mut pictured = Vec::new();
        let mut peers = HashMap::new();
        while chats.len() < CHAT_LIMIT {
            let Some(dialog) = patiently(dialogs.next()).await? else {
                break;
            };
            let peer = dialog.peer();
            // Without its access hash a chat cannot be read or written to.
            let Some(id) = peer.id().bot_api_dialog_id() else {
                continue;
            };
            let Some(reference) = patiently(peer.to_ref()).await? else {
                continue;
            };
            peers.insert(id, reference);
            let unread = match &dialog.raw {
                tl::enums::Dialog::Dialog(raw) => u32::try_from(raw.unread_count).unwrap_or(0),
                _ => 0,
            };
            let last = dialog.last_message.as_ref();
            let (kind, text) = last.map(describe).unwrap_or_default();
            chats.push(Chat {
                id,
                title: peer.name().unwrap_or("?").to_owned(),
                group: matches!(peer, Peer::Group(_)),
                unread,
                date: last.map_or(0, |message| message.date().as_second()),
                outgoing: last.is_some_and(Raw::outgoing),
                kind,
                text,
            });
            pictured.push((id, peer.clone()));
        }
        online.peers = peers;
        self.emit(Event::Chats(chats));
        if let Some(fetcher) = self.fetcher() {
            let task = tokio::spawn(fetcher.avatars(pictured));
            if let Some(old) = self.online()?.avatars.replace(task) {
                old.abort();
            }
        }
        Ok(())
    }

    async fn load_messages(&mut self, chat: i64) -> Result<(), Error> {
        let online = self.online()?;
        let peer = *online.peers.get(&chat).ok_or("that chat is gone")?;
        let mut found = online.client.iter_messages(peer).limit(HISTORY_LIMIT);
        let mut messages = Vec::new();
        let mut photos = Vec::new();
        let mut senders = Vec::new();
        let mut seen = HashSet::new();
        while let Some(message) = patiently(found.next()).await? {
            let (kind, text) = describe(&message);
            let photo = match message.media() {
                Some(Media::Photo(photo)) => {
                    let id = photo.id();
                    photos.push((id, photo));
                    Some(id)
                }
                _ => None,
            };
            let sender = message.sender();
            let sender_id = sender
                .and_then(|sender| sender.id().bot_api_dialog_id())
                .unwrap_or_default();
            if let Some(sender) = sender
                && seen.insert(sender_id)
            {
                senders.push((sender_id, sender.clone()));
            }
            messages.push(Message {
                id: message.id(),
                outgoing: message.outgoing(),
                sender: sender_id,
                from: sender
                    .and_then(|sender| sender.name())
                    .unwrap_or_default()
                    .to_owned(),
                date: message.date().as_second(),
                kind,
                text,
                photo,
            });
        }
        messages.reverse();
        self.emit(Event::Messages { chat, messages });
        if let Some(fetcher) = self.fetcher() {
            let task = tokio::spawn(async move {
                fetcher.clone().photos(photos).await;
                fetcher.avatars(senders).await;
            });
            if let Some(old) = self.online()?.photos.replace(task) {
                old.abort();
            }
        }
        Ok(())
    }
}
