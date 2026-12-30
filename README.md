<p align="center"><img src="docs/img/banner.en.webp" width="100%" alt="Coalition: win the city, make allies, watch your back"></p>

<p align="center">
<a href="https://github.com/sylvanoMTL/Board-Game-Test/actions/workflows/build.yml"><img src="https://github.com/sylvanoMTL/Board-Game-Test/actions/workflows/build.yml/badge.svg?branch=main" alt="build"></a>
</p>

<p align="center"><b>
<a href="#play">▶ Play</a> &nbsp;·&nbsp;
<a href="https://github.com/sylvanoMTL/Board-Game-Test/wiki/Home">📖 Illustrated guide</a> &nbsp;·&nbsp;
<a href="README.fr.md">🇫🇷 Français</a>
</b></p>

<p align="center">A strategy board game about city politics, for <b>1 to 32 players</b> on one map.<br>Everybody plays at the same time. No violence, but plenty of bad faith.</p>

<p align="center"><img src="docs/img/city.en.webp" width="760" alt="One campaign, week after week"><br>
<sub>A whole campaign: the colours show who leads each district.</sub></p>

## What you do

<table>
<tr><td width="50%"><img src="docs/img/place.en.webp" width="400" alt="🏘️ Win the city"></td><td width="50%">

### 🏘️ Win the city

Recruit activists, knock on doors, build.<br><br>Influence travels from one district to the next, and nothing is ever yours for good. Each place has its own power: television, police, university…

</td></tr>
<tr><td width="50%">

### 💀 Open their closets

Everybody starts with three skeletons. Find those of the others, keep them, and bring them out **at the worst moment**.<br><br>480 stories, such as:<br>*“A parrot paid as special adviser”*<br>*“An Olympic pool, three metres long”*<br>*“Grass painted green before each visit”*

</td><td width="50%"><img src="docs/img/know.en.webp" width="400" alt="💀 Open their closets"></td></tr>
<tr><td width="50%"><img src="docs/img/story.en.webp" width="400" alt="🔥 Survive a scandal"></td><td width="50%">

### 🔥 Survive a scandal

Pay for silence, apologise, deny everything or say nothing?<br><br>Each lie leaves a fresh skeleton. Press, police, judge, trial: it can end in jail.

</td></tr>
<tr><td width="50%">

### 🤝 Trust somebody (or not)

Make allies, promise to stand down, keep your word… or not.<br><br>Deputies win with the mayor: even when you are out of the race, you can still win.

</td><td width="50%"><img src="docs/img/letter.en.webp" width="400" alt="🤝 Trust somebody (or not)"></td></tr>
<tr><td width="50%"><img src="docs/img/vote.en.webp" width="400" alt="🗳️ Win the vote"></td><td width="50%">

### 🗳️ Win the vote

Two rounds, as in French cities. Voters of those who are out choose the closest ideas, and everything can still change.

</td></tr>
</table>

## Play

1. Open the [latest version](https://github.com/sylvanoMTL/Board-Game-Test/actions/workflows/build.yml?query=branch%3Amain+is%3Asuccess), click the first line, then download **Coalition-Windows.exe** or **Coalition-Linux** at the bottom of the page. *(GitHub asks you to sign in: the account is free.)*
2. Open the `.zip` file and double-click the program. The game opens in your browser.
3. Click **Play with friends** and let them scan the QR code. Or play alone against up to 31 bots.

<p align="center"><img src="docs/img/room.en.webp" width="760" alt="The room with its QR code"></p>

**Only one person downloads the game.** The others open the link, on a computer or a phone, on the same Wi-Fi or cable. To play from far away, it runs on a small server:

[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/sylvanoMTL/Board-Game-Test)

<p align="center"><img src="docs/img/phones.en.webp" width="760" alt="The game on a phone"></p>

## Up to 32 on one map

<p align="center"><img src="docs/img/crowd.en.webp" width="860" alt="32 candidates, 36 districts"></p>

From a quick duel of 8 weeks to a campaign of 24 weeks: city size, time, number of actions and level of the bots are up to you. With several cities, their mayors meet in a grand final.

## Learn more

| 📖 In the guide | |
|---|---|
| [Getting started](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Getting-started) | Install, invite, settings |
| [A week of campaign](https://github.com/sylvanoMTL/Board-Game-Test/wiki/A-week-of-campaign) | The board, the plan, the results |
| [The city and its districts](https://github.com/sylvanoMTL/Board-Game-Test/wiki/The-city-and-its-districts) | Influence, buildings, 36 special powers |
| [Votes and money](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Votes-and-money) | Themes, meetings, donors |
| [Dirty tricks and justice](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Dirty-tricks-and-justice) | Skeletons, scandals, police, jail |
| [Alliances and the vote](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Alliances-and-the-vote) | Deputies, two rounds, final total |
| [Tips and questions](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Tips-and-questions) | First game, several ways to win |

**Found a problem?** In the game, click **?** then **Report a problem**, and attach the file to an [issue](https://github.com/sylvanoMTL/Board-Game-Test/issues). It holds the version and what happened, without the names.

<details><summary><b>For developers</b></summary>

| Folder | Content |
|---|---|
| `core/` | Rules, bots, rooms and tables. Pure Rust, no network |
| `server/` | Serves the page and relays messages (WebSocket) |
| `wasm/` | The same core inside the browser, for solo play |
| `web/` | The page. All words are in `text.js`: add a language by adding a column |

```sh
cargo run --release                               # play
cargo test --release -- --nocapture               # tests, and game balance figures
./build-solo.sh                                   # solo version in one file: dist/index.html
```

`build-solo.sh` needs `rustup target add wasm32-unknown-unknown`.

</details>
