<p align="center">
  <img src="docs/assets/images/logo.svg" alt="Sapa logo" width="88" height="88">
</p>

<h1 align="center">Sapa</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A lightweight WhatsApp app for Linux, macOS, and Windows.</p>

<p align="center">
  <a href="https://adisaputra10.github.io/sapa/unduh/"><strong>Download</strong></a> ·
  <a href="docs/_guide/getting-started.md">Getting started</a> ·
  <a href="docs/_guide/using-sapa.md">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <img src="https://img.shields.io/badge/Linux_%C2%B7_macOS_%C2%B7_Windows-24292f" alt="Linux, macOS, and Windows">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
</p>

Sapa is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In our Linux test it opens in under a second and uses about 200 MB of
idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](docs/_reference/benchmarks.md).

The interface is available in English, Chinese (Simplified and Traditional),
Arabic, Czech, Dutch, French, German, Hebrew, Indonesian, Italian, Javanese,
Polish, Portuguese (Brazil and Portugal), Russian, Spanish, Sundanese, Turkish,
and Ukrainian.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light.png">
  <img src="docs/screenshot.png" alt="Sapa showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview">
</picture>

[Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

On Windows and Linux (x86_64), download an installer or package from the
[download page](https://adisaputra10.github.io/sapa/unduh/) (in Indonesian).

On macOS, or to build it yourself, build Sapa from source with a recent stable
[Rust](https://rustup.rs):

```sh
git clone https://github.com/adisaputra10/sapa
cd sapa
cargo install --path .
sapa
```

[Getting started](docs/_guide/getting-started.md) lists the libraries and tools
each platform needs.

## Link your phone

1. Open Sapa. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what Sapa has already stored. See
[Getting started](docs/_guide/getting-started.md) for the full
walkthrough and [How it links](docs/_reference/how-it-links.md) for the
details.

## Guides and help

The guides live in [docs/](docs/).

| You want to… | Read |
|---|---|
| Know what Sapa does and does not do yet | [What is Sapa?](docs/_guide/what-is-sapa.md) |
| Link your phone or build from source | [Getting started](docs/_guide/getting-started.md) |
| Learn messages, stickers, polls, and shortcuts | [Using Sapa](docs/_guide/using-sapa.md) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](docs/_reference/settings-and-files.md) |
| Make your own theme | [Making a theme](docs/_reference/themes.md) |
| Understand what stays on this computer | [How it links](docs/_reference/how-it-links.md) |
| Understand account risk | [Account safety](docs/_guide/what-is-sapa.md#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/adisaputra10/sapa/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux, macOS and Windows. Sapa keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## More native apps

**Want Spotify just as fast and native?** [Spotifast](https://spotifast.rocks)
is Sapa's sibling. Both are built on
[fastframe](https://fastframe.dev).

## Acknowledgements

Sapa is based on [ZapFast](https://github.com/crmne/zapfast) by crmne.

Sapa uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) typeface and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

Sapa is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).
