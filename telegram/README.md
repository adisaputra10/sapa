# Telegram backend (experiment)

A separate crate, not part of Sapa's build and not yet shown in its window.
It signs in, lists chats, reads recent messages and sends text.

1. Create your own `api_id` and `api_hash` at <https://my.telegram.org>.
2. In PowerShell, from this folder:

```powershell
$env:TG_ID = 'your api_id'
$env:TG_HASH = 'your api_hash'
cargo run
```

The two variables are optional: without them it asks, and hides the hash.

A start opens the account `main`. `add <name>` signs in to another one,
`use <name>` switches, and `accounts` lists them.

Each session file signs in to its account. They are kept in your local app data
(`paolino\sapa\data\telegram`), never in the repository.
