# Coalition

A strategy board game about city politics, for 2 to 8 players per city (up to 64 people in 8 linked cities).
Non-violent, in English and French, in the browser on computers and phones. *(Français plus bas.)*

## Play

1. Download the file for your computer from the [releases](../../releases) page, or from the latest run in the [Actions](../../actions) tab.
2. Double-click it. The game opens in your browser.
3. Click **Play with friends**, then share the link or the QR code.

Only one person needs the file. Friends just open the link, and it works at once on the same Wi-Fi.
Windows or macOS may warn about an unknown app, and ask to allow the network: accept, or friends cannot join.

**Friends in other homes?** The game must then run on a small server. This repository is ready for
[Render](https://render.com/deploy?repo=https://github.com/sylvanoMTL/Board-Game-Test) (free plan) or any host that accepts a `Dockerfile`.
Do it once, and everybody uses the same web address, with nothing to download.

## Rules in one minute

- Everyone secretly chooses **their actions at the same time** (3 to 6, more in a bigger city), then all happen at once. Most votes at the end wins.
- Before starting, choose the number of weeks (8 to 24), the size of the city and the level of the bots.
- Pick **3 themes** out of 12 to defend. They rise and fall gradually. The hottest themes of the debate bring votes, and you can change the subject.
- **Campaign** to lead districts, **build** to earn more from them, **block** your rivals.
- **Bonus votes** each week for a full line of districts, for one district of each colour, or for 4 touching districts.
- **Polls** are only estimates. Pay for a real one, or publish a fake one: voters follow the leader.
- **Dirty tricks** (rumours, fake scandals, fake polls, strikes, exploiting a crisis) are anonymous, but each one gives you a secret. Three secrets exposed end a career.
- Every place has its own **power**: Power & Water collects bills, the Police raid for free, the University knows the real polls…
- **Themes** heat up and cool down every week. Defend three of them, and change your programme when the wind turns.
- **Activists** convince undecided voters every week, posters only once. **Companies** give money, legally or as illegal commissions that leave secrets.
- **Skeletons in the closet**: everybody starts with three old stories that brought them money. Rivals can dig them up.
- **Voters** are nearly all undecided at first. When few hesitate, every vote you win is taken from the others.
- **Stand down** for another candidate: part of your voters follow, the others hesitate again. You become their deputy: every week you bring votes and money, act with your own money (dirty tricks included), and win with them. A candidate can have 2 deputies, then 3 in the second round. An elected deputy starts the next campaign with more votes and money.
- **Two election rounds** (3 players or more): at two thirds of the campaign, the best 2 to 4 qualify, and a quarter of their voters hesitate again. Half of the voters of the others choose a finalist with close ideas. The eliminated can join a finalist.
- **Scandals never strike without warning**: you see who found what, then pay for silence, apologise, deny or say nothing. A false story costs nothing, and you can find its author. The first weeks are free of attacks.
- Each week, a table explains why your votes, your money and the city's health changed. **Investigating** someone who hides a secret ruins them.
- Events are announced one week ahead, so you can plan for them.
- In a **crisis**, enough players must choose “Help the city” or everyone suffers. All help is added together.
- **Meridian**, an automatic company, buys districts. Take one back to win votes. If it leads 40% of them, the city declines; if it finishes first, everybody loses.
- Players who fall join the **press**: they expose, support, change the news, can win with the person they support, or run again. Latecomers start there too.
- With **several cities**, scandals and crises spill over, and the best players meet in a grand final where all the others are the press.

## Jouer (français)

1. Téléchargez le fichier pour votre ordinateur depuis [releases](../../releases), ou depuis la dernière exécution de l'onglet [Actions](../../actions).
2. Double-cliquez. Le jeu s'ouvre dans votre navigateur.
3. Cliquez sur **Jouer entre amis**, puis partagez le lien ou le QR code.

Une seule personne a besoin du fichier. Sur le même Wi-Fi, les autres ouvrent simplement le lien.
Pour jouer à distance, le jeu doit tourner sur un petit serveur (voir Render ci-dessus).

## For developers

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
