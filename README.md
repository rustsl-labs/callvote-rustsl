<p align="center">
  <img src="assets/banner.svg" alt="Callvote: let the players decide." width="100%">
</p>

<p align="center">
  <a href="https://github.com/rustsl-labs/callvote-rustsl/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rustsl-labs/callvote-rustsl?style=flat-square&color=E8622C"></a>
  <a href="https://github.com/rustsl-labs/callvote-rustsl/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/rustsl-labs/callvote-rustsl/total?style=flat-square&color=2B2F36"></a>
  <a href="https://github.com/rustsl-labs/callvote-rustsl/actions/workflows/build.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/rustsl-labs/callvote-rustsl/build.yml?branch=main&style=flat-square&label=build"></a>
  <a href="https://github.com/rustsl-labs/rust-sl"><img alt="rust-sl 1.4.0 or newer" src="https://img.shields.io/badge/rust--sl-1.4.0%2B-2B2F36?style=flat-square"></a>
  <img alt="Made in Brazil" src="https://img.shields.io/badge/made%20in-Brazil%20%F0%9F%87%A7%F0%9F%87%B7-009C3B?style=flat-square&labelColor=FFDF00">
</p>

Players call votes, everybody answers with a key or a command, and the server does what they want.

| | Command | What happens if it passes |
|:---:|---|---|
| 👢 | `callvote kick <player> <reason>` | The player is kicked |
| 💀 | `callvote kill <player> <reason>` | The player dies |
| ☢️ | `callvote nuke` | The warhead goes off |
| 🚁 | `callvote respawnwave` | MTF or Chaos spawn |
| 🔄 | `callvote restartround` | The round ends and restarts |
| 🔫 | `callvote ff` | Friendly fire goes on or off for this round |
| ❓ | `callvote binary <question>` | Nothing, but you know what they think |
| 📋 | `callvote custom "<question>" <option>(<text>) ...` | The same, with your own options |

This is a Rust port of [Callvote](https://github.com/Callvote/Callvote) 6.9.0 for
[rust-sl](https://github.com/rustsl-labs/rust-sl) servers. The [documentation](https://callvote.me/)
of the original explains the commands in more detail.

## 📦 Installing

It needs rust-sl **1.4.0** or newer.

1. Download the file for your system from the
   [latest release](https://github.com/rustsl-labs/callvote-rustsl/releases/latest):

   | System | File |
   |---|---|
   | Windows | `callvote.dll` |
   | Linux | `libcallvote.so` |

2. Put it in `RustSL/plugins/<port>`, or in `RustSL/plugins/global` to use it on every server of the
   computer.
3. Restart the server, or type `plugins reload` in its console.
4. Say who may call votes. **Nobody can until you do.** For example, in
   `RustSL/configs/<port>/permissions.toml`:

   ```toml
   [default]            # everybody
   permissions = ["cv.callvotekick", "cv.callvoterestartround"]

   [moderator]
   permissions = ["cv.callvotecustom", "cv.stopvote", "cv.managequeue", "cv.untouchable"]
   ```

<details>
<summary>Where is the <code>RustSL</code> folder?</summary>

| System | Folder |
|---|---|
| Windows | `%AppData%\SCP Secret Laboratory\RustSL` |
| Linux | `~/.config/SCP Secret Laboratory/RustSL` |

</details>

## 🗳️ Voting

Open the console of the game (the key under Esc) and type a dot and the option: `.yes`, `.no`,
`.mtf`, `.ci` or whatever the vote asks for. Or press a key: Y, U, I and O are only suggestions, and
everybody can choose their own in the server-specific settings.

`callvote`, or just `cv`, works in the console of the game with a dot before it, in the Remote Admin
panel and in the console of the server.

<details>
<summary>The other commands</summary>

| Command | What it does |
|---|---|
| `callvote help` | Lists the commands |
| `callvote stopvote` | Ends the vote now, and counts what is there |
| `callvote stopvote x` | With anything after it, the vote ends without a result |
| `callvote rig <option> [votes]` | Adds votes nobody gave |
| `callvote queue` | Shows which votes are waiting |
| `callvote queue pause` | Stops the queue, or lets it go on |
| `callvote queue clear` | Empties the queue |
| `callvote queue removeplayer <player>` | Takes out the votes a player called |
| `callvote queue removetype <type>` | Takes out one type, like `Kick` or `RespawnWave` |
| `callvote queue removeindex <number>` | Takes out one vote. The first is 0 |
| `callvote translation [language]` | Changes the language. Without one, it asks [ipinfo.io](https://ipinfo.io) where the server is |

</details>

<details>
<summary>The permissions</summary>

| Permission | What it allows |
|---|---|
| `cv.callvotekick`, `cv.callvotekill`, `cv.callvotenuke`, `cv.callvoterespawnwave`, `cv.callvoterestartround`, `cv.callvoteff` | Calling that vote |
| `cv.callvotecustom` | `callvote binary` and `callvote custom` |
| `cv.bypass` | Calling votes as early and as often as you like |
| `cv.unlimitedvotes` | Calling votes as often as you like |
| `cv.untouchable` | Nobody can call a vote to kick or kill you |
| `cv.stopvote` | `callvote stopvote` |
| `cv.managequeue` | Changing the queue |
| `cv.translation` | `callvote translation` |
| `cv.superadmin+` | `callvote rig` |

</details>

## ⚙️ Settings

The first start writes `config.toml` and `translation.toml` in `RustSL/configs/<port>/Callvote`.
Change them and type `plugins reload`.

```toml
vote_duration = 30        # seconds
threshold_kick = 30       # percent of the players who have to agree
max_wait_restart_round = 300.0  # not in the first five minutes
```

<details>
<summary>What every setting does</summary>

| Key | Default | What it does |
|---|:---:|---|
| `is_enabled` | `true` | Turns the whole plugin on or off |
| `enable_queue` | `true` | Whether votes wait for the one before. Without it, there is one at a time |
| `enable_kick`, `enable_kill`, `enable_ff`, `enable_nuke`, `enable_respawn_wave`, `enable_round_restart` | `true` | Turns a kind of vote on or off |
| `vote_duration` | `30` | How long a vote lasts, in seconds |
| `max_amount_of_votes_per_round` | `10` | How many votes each player can call in a round |
| `max_wait_kick`, `max_wait_kill`, `max_wait_ff`, `max_wait_nuke`, `max_wait_respawn_wave`, `max_wait_restart_round` | `0.0` | How many seconds of the round have to pass first |
| `threshold_kick`, `threshold_kill`, `threshold_ff`, `threshold_nuke`, `threshold_respawn_wave`, `threshold_restart_round` | `30` | How many percent of the players have to agree. There also have to be more of them than against it |
| `message_size` | `0` | The size of the text. 0 fits it to the length |
| `refresh_interval` | `1.0` | How often the votes on the screen are counted again, in seconds |
| `final_results_duration` | `5` | How long the results stay, in seconds |
| `queue_size` | `5` | How many votes can wait |
| `discord_webhook` | | The address of a Discord webhook that gets the results |
| `enable_s_s_menu` | `true` | Whether there are keys in the server-specific settings |
| `header_setting_id`, `yes_keybind_setting_id`, `no_keybind_setting_id`, `mtf_keybind_setting_id`, `ci_keybind_setting_id` | `887` to `891` | Their numbers, if another plugin has the same |

</details>

`callvote translation` knows `english`, `chinese`, `french`, `polish`, `portuguese`, `russian` and
`turkish`, or codes like `br`. It replaces `translation.toml`, your own changes included.

## 🔀 Differences from the original

What is missing:

- **Messages are always broadcasts.** RueI and HintServiceMeow don't exist for rust-sl, so
  `message_provider` and `hint_y_coordinate` are gone.
- **Discord only works with a webhook.** SCPDiscord and DiscordLab don't exist for it either, so
  `discord_channel_id` is gone.
- **Other plugins can't call votes.** The original has an interface for that.

What works better:

- **`cv.untouchable` protects.** In the original, only players *with* it can be kicked.
- **The wave with more votes comes.** In the original, MTF always win once they reach the threshold.
- **Friendly fire goes back to normal in the next round**, and the vote does what its question says,
  even if somebody changed it while the vote was waiting.
- **The next vote waits until the results are gone**, and everybody who is there when it starts can
  vote.
- **Votes that were refused don't count** for `max_amount_of_votes_per_round`.
- **`vote_duration` is always in seconds**, also if `refresh_interval` isn't 1.
- **Two options can't have the same name**, and one that is called like a command of the game, such as
  `help`, becomes `.cvhelp`.
- **Discord doesn't get the names of players with Do Not Track.**
- **The translations come with the plugin** instead of from GitHub, as TOML. A few texts that said
  the opposite, showed the wrong number or were left out by a typo are corrected.

## 🛠️ Building

You need stable Rust:

```sh
cargo build --release
```

The library is in `target/release`.

## 💛 Credits

The original [Callvote](https://github.com/Callvote/Callvote) is by
**[PatPeter](https://github.com/PatPeter)** and **[Unbistrackted](https://github.com/Unbistrackted)**,
with work by babyboucher, [Playeroth](https://github.com/Playeroth) and
[Edi369](https://github.com/Edi369). The translations are by Firething, Unbistrackted, tobto_37049,
tgbhy, .piwnica2137, wand098 and falsevorlosaf. The Rust port is by
**[TryPr0x](https://trypr0x.lol)**.

Like the original, it is under the [Modified BSD License](LICENSE).
