---
title: WhatsApp on Linux
description: WhatsApp has no Linux app. Sapa is a native WhatsApp client for Linux, built from source.
permalink: /whatsapp-on-linux/
nav_order: 4
seo:
  title: "WhatsApp for Linux: a Native App"
---

WhatsApp makes apps for phones, Windows and macOS, and none for Linux. On a
Linux desktop you have three choices:

- **WhatsApp Web in a browser tab.** It works everywhere, but it is a tab:
  it closes with the browser, and the page with its browser processes takes
  about a gigabyte of memory.
- **An app that wraps WhatsApp Web.** It gives WhatsApp a window and a tray
  icon, but inside it is still the web page and a browser engine.
- **A native client such as Sapa.** It speaks WhatsApp's linked-device
  protocol itself, with no web page and no browser engine.

Sapa is a single binary written in Rust. In our Linux test it opens in
under a second and uses about 200 MB of memory, against 1.13 GB for WhatsApp
Web and its Chromium processes. [See the measurements]({{ '/benchmarks/' | relative_url }}).

<img class="VPImage dark" src="{{ '/screenshot.png' | relative_url }}" alt="Sapa showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview" width="1800" height="1360">
<img class="VPImage light" src="{{ '/screenshot-light.png' | relative_url }}" alt="Sapa showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview" width="1800" height="1360">

## Install it

Sapa has no published releases yet, so build it from source with a recent
stable [Rust](https://rustup.rs):

```sh
git clone https://github.com/adisaputra10/sapa
cd sapa
cargo install --path .
sapa
```

[Getting started]({{ '/getting-started/' | relative_url }}) lists the libraries it needs. Then link Sapa from your
phone, under **Linked devices**.

## What it does on Linux

- **Your chats, stored on your computer.** Messages are kept in an encrypted
  file, with the key in your desktop's keyring, and older messages come from
  your phone as you scroll.
- **Voice and video calls.** Place and answer one-to-one calls, with your
  choice of microphone, speaker and camera.
- **It stays running.** Closing the window keeps Sapa in the tray, and
  notifications open the chat at the message they announced.
- **Your desktop's look.** Light, dark or the system's, your own colour
  themes, and on Omarchy your desktop theme.
- **Several numbers.** Link more than one WhatsApp number and switch between
  them in one window.

[Everything Sapa does]({{ '/what-is-sapa/' | relative_url }}), and what it does not do yet.

## Questions

### Can you install WhatsApp on Linux?

Not WhatsApp's own app: there isn't one. You can use WhatsApp Web in a
browser, or install a client such as Sapa, which links to your account
the way WhatsApp Web does.

### How do I use WhatsApp on Ubuntu?

Build Sapa from source as above, run `sapa`, and scan the QR code with your phone under **Linked devices**.

### Does my phone need to stay on?

No. Sapa is a linked device, like WhatsApp Web, so it sends and receives
messages while your phone is off. Older history comes from your phone, so
scrolling further back than Sapa has stored waits for the phone to be
online.

### Is it free?

Yes. Sapa is open source under the MIT licence, and the code is
[on GitHub](https://github.com/adisaputra10/sapa).

### Is it safe for my account?

Sapa is an unofficial client, and using one may be against WhatsApp's
terms. It links as a normal companion device and never automates or sends
messages in bulk, but WhatsApp may still restrict accounts that use
unofficial clients. [Account safety]({{ '/what-is-sapa/#account-safety' | relative_url }}) says
more.
