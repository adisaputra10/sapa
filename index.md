# Sapa

{::nomarkdown}

# Sapa: WhatsApp, native and fast.

WhatsApp makes no app for Linux, and its Windows app is WhatsApp Web in a browser window. Sapa is a desktop app with no browser inside. Link your phone, and your chats are on your computer.

[Build Sapa from source](/sapa/getting-started/)

[Star](https://github.com/adisaputra10/sapa)

Built with [fastframe](https://fastframe.dev)

Sapa in dark mode with demo chats: a PDF, two voice messages, a quoted reply and a link preview The same demo chat in light mode

## Chat without a browser running underneath

On Linux, WhatsApp means a browser tab or an app that wraps one. On Windows, WhatsApp's own app now [loads WhatsApp Web in Microsoft's WebView2](https://www.notebookcheck.net/WhatsApp-ditches-native-Windows-11-app-in-favor-of-Microsoft-WebView2.1063682.0.html). Sapa speaks WhatsApp's linked-device protocol itself, so there is no web page to load.

In our Linux test, Sapa used 150 MB of memory. WhatsApp Web in Chromium used 1.13 GB.

Memory in use, idle (PSS, lower is better)

Sapa 150 MB

WhatsApp Web in Chromium 1,128 MB

Sapa 0.13.1 and Chromium 152 on one Linux desktop, same account, median of four paired runs, 15 September 2026. [How we measured](/sapa/benchmarks/).

## Calls ring on your computer

Answer and place voice and video calls, and pick the microphone, speaker and camera for each one. Group calls work too, as an experiment.

[Calls in the guide](/sapa/using-sapa/#calls)

A demo video call with Ada Lovelace: her video fills the screen, your own camera sits in a corner, and the microphone, camera, speaker and hang-up buttons run along the bottom

## Every number in one window

Link your work and personal numbers and switch with a click on your picture. A dot tells you when another one has unread chats.

[Link another number](/sapa/getting-started/#link-with-your-phone)

The account switcher open over the rail with two demo numbers, the second showing two unread chats, and Add account below them

## Your history stays on your computer

Chats live in an [encrypted archive](/sapa/settings-and-files/#archive-encryption), its key in your system's keyring. Scroll up and older messages come from your phone. [Export any chat](/sapa/settings-and-files/#chat-exports) as text, with its attachments. Lock [a chat behind a code](/sapa/using-sapa/#locked-chats), or [the whole window](/sapa/settings-and-files/#app-lock) behind a password.

The Export chat dialog over a demo chat, with the option to include downloaded attachments as a ZIP

## Close the window, stay reachable

Sapa keeps running in the tray. A notification opens the chat at the message it announced, and the unread count sits on the taskbar or the Dock.

[Notifications and the tray](/sapa/using-sapa/#notifications-and-the-tray)

## It looks like your desktop

Light, dark or your system's choice. On Omarchy it follows your theme. Or write your own colours in a few lines:

```
{
  "base": "dark",
  "colors": {
    "window": "#282828",
    "panel": "#1d2021",
    "surface": "#32302f",
    "text": "#ebdbb2",
    "accent": "#b8bb26"
  }
}
```

[Make a theme](/sapa/themes/#a-first-theme)

A demo chat with Ada Lovelace in the Nord theme The same chat in the light Catppuccin Latte theme

## The rest of WhatsApp, on your desk

**[Write as on your phone](/sapa/using-sapa/#writing)**

Formatting, replies, edits, reactions, forwards, stickers, GIFs, polls, and view-once photos and videos.

**[Media plays where it lands](/sapa/using-sapa/#videos-and-photos)**

Voice messages, videos, round videos, GIFs and animated stickers.

**[Answer by voice](/sapa/using-sapa/#voice-messages)**

Record from the message field; unheard messages play one after another.

**[Keep chats in order](/sapa/using-sapa/#chats)**

Pins, stars, labels, favorites and mute, in sync with your phone.

**[Run your groups](/sapa/using-sapa/#chats)**

Create them, add people, choose admins and permissions, share the invite link.

**[Business messages work](/sapa/using-sapa/#interactive-messages)**

Reply buttons and lists send your choice; copy-code buttons copy.

**[Keyboard first](/sapa/using-sapa/#notifications-and-the-tray)**

Shortcuts for search, switching chats, replying and recording.

**[Copy a conversation](/sapa/using-sapa/#copying)**

Sweep across messages and paste them with time and sender.

**[Screen readers](/sapa/using-sapa/#screen-readers)**

Move through messages, each read with its sender and time.

**[Your language](/sapa/settings-and-files/#settings)**

17 of them, English included.

## What Sapa will never add

**A browser engine**

Nothing to update but the app.

**Telemetry, or an account with us**

Nothing sits between you and WhatsApp.

**Bots or bulk sending**

WhatsApp bans accounts for automation, so Sapa stays a client you use by hand.

### Is it safe for my account?

Sapa is unofficial. It links like WhatsApp Web, sends normal receipts and never sends anything on its own. WhatsApp may still restrict accounts that use unofficial clients. Read more under [account safety](/sapa/what-is-sapa/#account-safety).

Not yet: status posts, communities, screen sharing and creating call links.

## WhatsApp, native and fast.

[Build Sapa from source](/sapa/getting-started/)



{:/nomarkdown}
