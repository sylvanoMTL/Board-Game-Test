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

- Everyone secretly chooses **3 actions at the same time**, then all happen at once. Most votes at the end wins.
- **Campaign** to lead districts, **build** to earn more from them, **block** your rivals.
- **Pacts** pay only if both players choose each other. **Investigating** someone who hides a secret ruins them.
- Events are announced one round ahead, so you can plan for them.
- In a **crisis**, enough players must help the city or everyone suffers.
- **Meridian**, an automatic company, buys districts. If it finishes first, everybody loses.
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
