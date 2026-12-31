//! A console for trying the Telegram backend before it has a window. It is
//! for a person typing by hand: it has no bots, scripts or scheduled sending.

mod backend;
mod command;
mod config;

use std::io::{BufRead, IsTerminal, Write};

use backend::{Backend, Error, Prompt};
use command::Command;
use config::{Config, FIRST_ACCOUNT};

const CHAT_LIMIT: usize = 30;

struct Console;

fn ask(question: &str) -> std::io::Result<()> {
    print!("{question}");
    std::io::stdout().flush()
}

fn read_line() -> std::io::Result<Option<String>> {
    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line)?;
    Ok((read > 0).then_some(line))
}

impl Prompt for Console {
    fn line(&mut self, question: &str) -> std::io::Result<String> {
        ask(question)?;
        read_line()?.ok_or_else(|| std::io::ErrorKind::UnexpectedEof.into())
    }

    fn secret(&mut self, question: &str) -> std::io::Result<String> {
        rpassword::prompt_password(question)
    }
}

/// Control characters from a message must not drive the terminal.
fn printable(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// Connects an account and signs it in, asking what Telegram needs.
async fn open(config: &Config, name: &str) -> Result<Backend, Error> {
    let backend = Backend::connect(config, name).await?;
    backend.sign_in(&mut Console).await?;
    Ok(backend)
}

async fn run(config: &Config) -> Result<(), Error> {
    let mut current = FIRST_ACCOUNT.to_owned();
    let mut backend = open(config, &current).await?;
    println!("Signed in.\n{}", command::HELP);
    loop {
        ask(&format!("{current}> "))?;
        let Some(line) = read_line()? else {
            return Ok(());
        };
        let done = match command::parse(&line) {
            Ok(Command::Quit) => return Ok(()),
            Ok(Command::Help) => {
                println!("{}", command::HELP);
                Ok(())
            }
            Ok(Command::Accounts) => config::accounts(&config.folder)
                .map(|names| {
                    for name in names {
                        let mark = if name == current { '*' } else { ' ' };
                        println!("{mark} {name}");
                    }
                })
                .map_err(Error::from),
            Ok(Command::Add { name }) if config.session(&name).exists() => {
                println!("{name} is already there, type `use {name}`.");
                Ok(())
            }
            Ok(Command::Use { name }) if !config.session(&name).exists() => {
                println!("No account {name}, type `add {name}`.");
                Ok(())
            }
            Ok(Command::Use { name }) if name == current => Ok(()),
            // A failed sign-in leaves the current account in place.
            Ok(Command::Add { name } | Command::Use { name }) => {
                open(config, &name).await.map(|opened| {
                    backend = opened;
                    current = name;
                    println!("Now on {current}.");
                })
            }
            Ok(Command::Chats) => backend.chats(CHAT_LIMIT).await.map(|chats| {
                for (index, chat) in chats.iter().enumerate() {
                    println!("{:>3}  {}", index + 1, printable(&chat.title));
                }
            }),
            Ok(Command::History { chat, limit }) => {
                backend.history(chat, limit).await.map(|messages| {
                    for message in messages {
                        println!("{}: {}", printable(&message.from), printable(&message.text));
                    }
                })
            }
            Ok(Command::Send { chat, text }) => {
                backend.send(chat, &text).await.map(|()| println!("Sent."))
            }
            Err(reason) => {
                println!("{reason}");
                Ok(())
            }
        };
        if let Err(error) = done {
            println!("Error: {error}");
        }
    }
}

#[tokio::main]
async fn main() {
    if !std::io::stdin().is_terminal() {
        eprintln!("This console is for a person at a terminal.");
        std::process::exit(2);
    }
    let config = match Config::default_folder()
        .and_then(|folder| Config::load(|key| std::env::var(key).ok(), &mut Console, folder))
    {
        Ok(config) => config,
        Err(reason) => {
            eprintln!("{reason}");
            std::process::exit(2);
        }
    };
    if let Err(error) = run(&config).await {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn terminal_control_characters_are_blanked() {
        assert_eq!(super::printable("a\u{1b}[2Jb\nc"), "a [2Jb c");
    }
}
