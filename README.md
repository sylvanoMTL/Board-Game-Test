# Coalition

A strategy board game about city politics, for 2 to 8 players per city, up to 16 on one big map (and up to 64 people in linked cities).
Non-violent, in English and French, in the browser on computers and phones. *(Français plus bas.)*

## Play

1. Download the file for your computer from the [releases](../../releases) page, or from the latest run in the [Actions](../../actions) tab.
2. Double-click it. The game opens in your browser.
3. Click **Play with friends**, then share the link or the QR code.

Only one person needs the file. Friends just open the link, and it works at once on the same internet box, by Wi-Fi or cable. If the computer has several addresses, the game lists them all: try another one if a friend cannot join.
Windows or macOS may warn about an unknown app, and ask to allow the network: accept, or friends cannot join.

**Friends in other homes, or a browser that insists on https?** The game must then run on a small server. This repository is ready for
[Render](https://render.com/deploy?repo=https://github.com/sylvanoMTL/Board-Game-Test) (free plan) or any host that accepts a `Dockerfile`.
Do it once, and everybody uses the same web address, with nothing to download.

At the end of a game, **Save the log** keeps what happened each week in a file, with the version of the game and without the names. Useful to report a problem.

## Rules in one minute

- Everyone secretly chooses **their actions at the same time** (4 to 6, more in a bigger city), then all happen at once. Most votes at the end wins.
- Before starting, choose the number of weeks (8 to 24), the size of the city and the level of the bots.
- **Recruit activists** in a district, then **campaign** there to win influence, a share of its people. **Build** where you lead (each floor brings its leader $2 a week, and makes the next one $1 more expensive) or **hire a friend** (two floors at once for a third of the price, and a skeleton in your closet), **block** your rivals.
- **Influence is alive**: it spreads to the neighbouring districts and a little to the whole city, and people forget, above all whoever has the most. Every week, each district gives votes and money to everybody, by influence.
- **Bonus votes** each week for a full line of districts, for districts of 4 different colours, or for 4 touching districts.
- **Polls** are only estimates. Pay for a real one, or publish a fake one: voters follow the leader.
- **Dirty tricks** are anonymous, from the smallest to the biggest: a rumour ($7, no trace), a fake poll ($10, 1 fresh skeleton), a fake scandal ($15, 2), a bribe to the police or the judge ($30, 4). Six of them exposed can end a career.
- Every place has its own **power**: Power & Water collects bills, the Police raid for free, the University knows the real polls…
- **Themes**: at the start, everybody takes 3 of the 16 themes, one at a time, and at most 3 candidates share one. People rate each theme from 0 to 5, spread like a bell curve: this is the votes it brings each week. Most popular themes last, some fall, and a weak one may rise. Each week 3 themes come into the spotlight: 6 more votes for a right guess, shared between those who speak about the same theme. Each week, speak about one of yours, for free, or replace another one. A political scientist sees the changes coming.
- **Meetings** are booked 1 to 3 weeks ahead, on one of your themes. A full hall brings votes and makes the theme more popular; an empty one harms both.
- **Contradictions**: after a proven scandal, a skeleton in the papers or a gift from a company, nobody believes a candidate on some themes for a while. An ecologist with a huge SUV gets laughed at. The game always warns before booking.
- **Plots**: a barometer shows how tense it is. A secret agent tells who prepares what against whom.
- **Activists** convince undecided voters every week, but must be paid. The strongest side attracts those of the others. Posters work only once. **Donors** are legal: only the districts you lead, and bigger ones when you build there.
- **Dirty money** pays more but leaves fresh skeletons: one for every $7, won or paid as a bribe. When somebody finds them, a **case** starts: press, police, judge, trial. Pay everybody for several weeks, confess early, or risk your career. Rivals can bribe the police, then the judge: silence and penalties cost as much again each time.
- **Suspicion** grows every week with your fresh skeletons, and always ends in a case. You can slow it down, not stop it. Punishments add up: each conviction makes the next one heavier, in votes and money; then a trial means **jail**.
- **Vendetta**: whoever attacks you in the open gives you one extra action, for anything, for each attacker, three at most. Looking into theirs is free.
- **Jail**: no votes, no money, no influence, and those you helped lose votes. You can still accuse others before the judge; one false accusation and you are silent for good.
- **Out of the race**, you keep half of the actions. Support or money for a finalist earns favours: the best helper of the new mayor becomes deputy, and the mayor freely picks one more, promise or not.
- **Rumours** leave a mark, true or false, until their author goes to jail.
- **Cities** go from 3 × 3 to 6 × 6 districts, with 2 to 8 actions a week. Big ones add Nature (votes while it is wild) and Institutions (less suspicion).
- **Several ways to win**: activists, themes, money, dirty tricks, alliances or helping the city have about the same chances. Visits every week tire people, and whoever brings a scandal out wins a part of the voters lost: the more credible, popular, present in the media and honest, the more. Several people share them.
- **Fights**: one place shows who attacked you, what you already did to your target, and the best next blow.
- **Against the clock**: the week ends when everybody is ready, never before 15 seconds. Finish in the first half of the time to win $2.
- **Before each week**, settle one by one what waits for you: a visitor with an honest gift, an envelope or a petition, and the proposals of the others.
- **Alliances** need a common theme; if there is none, the one who stays chooses it and the other follows, for one action each. You can also cooperate and promise to stand down later, and lie. Two people who cooperate do not campaign in each other's districts, but can build there: both win votes and share the money. A refusal costs votes to the one who asked. Cooperation and teams can be **broken** for free, but it costs 5% of your votes, or half of what a deputy brought, and 12 points of credibility, and the other one gets a vendetta. No open attack against somebody you cooperate with.
- **Skeletons in the closet**: everybody starts with three old stories that brought them money. Each dirty trick adds a fresh one. Whoever searches a closet finds an old one, which costs votes, or a fresh one, which opens a case, and **keeps it for the right moment**. A scandal is bigger when its victim is not believed, not popular and weak in the media. 480 old stories (`web/bones.js`): with up to 32 people, nobody is offered the same one as somebody else.
- **Voters** are nearly all undecided at first. When few hesitate, every vote you win is taken from the others.
- **Stand down** for another candidate: part of your voters follow, the others hesitate again. You become their deputy: every week you bring votes and money, act with your own money, and win with them. Bots ask the person they work for before any attack. A candidate can have 2 deputies, then 3 in the second round. An elected deputy starts the next campaign with more votes and money.
- **Two election rounds** (3 players or more): at 85% of the campaign, more than half of the votes cast wins at once. Otherwise, as in French cities, everybody with 10% of the votes cast qualifies (always the best two; 25% can be chosen instead), and a quarter of their voters hesitate again. Half of the voters of the others choose a finalist with close ideas. The eliminated can join a finalist.
- **Scandals never strike without warning**: you see who found what, then pay for silence, apologise, deny (no votes lost today, but lies become fresh skeletons) or say nothing. A false story costs nothing, and you can find its author. The first weeks are free of attacks.
- Each week, a table explains why your votes, your money and the city's health changed. **Investigating** someone who hides a fresh skeleton ruins them. The city’s health drops with failed crises, skeletons made public and corruption cases; it only heals when people help in a quiet week.
- **Credibility**: every candidate has it, from 0 to 100%. Scandals, skeletons, trials and broken words lower it, and then campaigns and themes work less well. A barometer shows popularity against credibility.
- **Money**: bribes cost more to the rich, and beyond $10 per action, a quarter of the rest is spent every week. Invest it.
- **Storms**: each other kind of attack on the same person in the same week doubles the damage, up to a quarter of their votes. An apology calms it.
- **Step by step**: an action that needs another one first is greyed out and says so, for example the police need a proof. Planning is live, first come first served.
- Events are announced one week ahead, so you can plan for them.
- **A gift to the city**: $10, $20 or $30 repair up to everything, and bring votes and credibility.
- In a **crisis**, enough players must choose “Help the city” or everyone suffers. All help is added together.
- **Meridian**, an automatic company, buys districts. Take one back to win votes. If it leads half of them, the city declines; if it finishes first, everybody loses. You can also play without it.
- Players who fall join the **press**: they expose, support, change the news, can win with the person they support, or run again: some faithful activists come back too. Latecomers start there too.
- With **several cities**, scandals and crises spill over, and a grand final brings together the mayor of each city, one deputy, then the next places; all the others are the press. So an ally can go before the runner-up. A better rank brings more votes, money, activists and credibility; skeletons and what the others found follow too.

## Games played

The program saves each game by itself in the folder `Coalition-parties` next to it, for example `0012_Port-Clair_cf5fe02.json`: the number, the city and the build. Nothing is sent, and there are no names inside. The home page lists them. “Report a problem”, under “?”, saves what is on the screen with a few words.

## Jouer (français)

1. Téléchargez le fichier pour votre ordinateur depuis [releases](../../releases), ou depuis la dernière exécution de l'onglet [Actions](../../actions).
2. Double-cliquez. Le jeu s'ouvre dans votre navigateur.
3. Cliquez sur **Jouer entre amis**, puis partagez le lien ou le QR code.

Une seule personne a besoin du fichier. Sur la même box, en Wi-Fi ou par câble, les autres ouvrent simplement le lien. Si un ami n'y arrive pas, essayez une autre des adresses affichées.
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
