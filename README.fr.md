<p align="center"><img src="docs/img/banner.fr.webp" width="100%" alt="Coalition : gagnez la ville, faites des alliés, surveillez vos arrières"></p>

<p align="center">
<a href="https://github.com/sylvanoMTL/Board-Game-Test/actions/workflows/build.yml"><img src="https://github.com/sylvanoMTL/Board-Game-Test/actions/workflows/build.yml/badge.svg?branch=main" alt="build"></a>
</p>

<p align="center"><b>
<a href="#jouer">▶ Jouer</a> &nbsp;·&nbsp;
<a href="https://github.com/sylvanoMTL/Board-Game-Test/wiki/Home">📖 Guide illustré</a> &nbsp;·&nbsp;
<a href="README.md">🇬🇧 English</a>
</b></p>

<p align="center">Un jeu de stratégie sur la politique d’une ville, de <b>1 à 32 joueurs</b> sur la même carte.<br>Tout le monde joue en même temps. Aucune violence, mais beaucoup de mauvaise foi.</p>

<p align="center"><img src="docs/img/city.fr.webp" width="760" alt="Une campagne, semaine après semaine"><br>
<sub>Une campagne entière : les couleurs montrent qui dirige chaque quartier.</sub></p>

## Ce qu’on y fait

<table>
<tr><td width="50%"><img src="docs/img/place.fr.webp" width="400" alt="🏘️ Gagner la ville"></td><td width="50%">

### 🏘️ Gagner la ville

Recrutez des militants, faites du porte-à-porte, construisez.<br><br>L’influence passe d’un quartier à l’autre, et rien n’est jamais acquis. Chaque lieu a son pouvoir : télévision, police, université…

</td></tr>
<tr><td width="50%">

### 💀 Fouiller les placards

Chacun commence avec trois squelettes. Trouvez ceux des autres, gardez-les, et sortez-les **au pire moment**.<br><br>480 histoires, par exemple :<br>*« Un perroquet payé comme conseiller spécial »*<br>*« Une piscine olympique de trois mètres »*<br>*« La pelouse peinte en vert avant chaque visite »*

</td><td width="50%"><img src="docs/img/know.fr.webp" width="400" alt="💀 Fouiller les placards"></td></tr>
<tr><td width="50%"><img src="docs/img/story.fr.webp" width="400" alt="🔥 Survivre à un scandale"></td><td width="50%">

### 🔥 Survivre à un scandale

Acheter le silence, s’excuser, tout nier ou ne rien dire ?<br><br>Chaque mensonge laisse un nouveau squelette. Presse, police, juge, procès : cela peut finir en prison.

</td></tr>
<tr><td width="50%">

### 🤝 Faire confiance (ou pas)

Alliez-vous, promettez de vous désister, tenez parole… ou pas.<br><br>Les adjoints gagnent avec le maire : même hors course, on peut encore gagner.

</td><td width="50%"><img src="docs/img/letter.fr.webp" width="400" alt="🤝 Faire confiance (ou pas)"></td></tr>
<tr><td width="50%"><img src="docs/img/vote.fr.webp" width="400" alt="🗳️ Gagner l’élection"></td><td width="50%">

### 🗳️ Gagner l’élection

Deux tours, comme en France. Les électeurs des éliminés choisissent les idées les plus proches, et tout peut encore changer.

</td></tr>
</table>

## Jouer

1. Ouvrez la [dernière version](https://github.com/sylvanoMTL/Board-Game-Test/actions/workflows/build.yml?query=branch%3Amain+is%3Asuccess), cliquez sur la première ligne, puis téléchargez **Coalition-Windows.exe** ou **Coalition-Linux** en bas de la page. *(GitHub demande de se connecter : le compte est gratuit.)*
2. Ouvrez le fichier `.zip` et double-cliquez sur le programme. Le jeu s’ouvre dans votre navigateur.
3. Cliquez sur **Jouer entre amis** et faites scanner le QR code. Ou jouez seul·e, contre 31 robots au plus.

<p align="center"><img src="docs/img/room.fr.webp" width="760" alt="Le salon et son QR code"></p>

**Une seule personne télécharge le jeu.** Les autres ouvrent le lien, sur ordinateur ou sur téléphone, avec la même box. Pour jouer à distance, il tourne sur un petit serveur :

[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/sylvanoMTL/Board-Game-Test)

<p align="center"><img src="docs/img/phones.fr.webp" width="760" alt="Le jeu sur téléphone"></p>

## Jusqu’à 32 sur la même carte

<p align="center"><img src="docs/img/crowd.fr.webp" width="860" alt="32 candidats, 36 quartiers"></p>

Du duel rapide en 8 semaines à la grande campagne de 24 : taille de la ville, temps, nombre d’actions et niveau des robots, tout se règle. Avec plusieurs villes, les maires se retrouvent en grande finale.

## En savoir plus

| 📖 Dans le guide | |
|---|---|
| [Premiers pas](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Premiers-pas) | Installer, inviter, régler |
| [Une semaine de campagne](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Une-semaine-de-campagne) | Le plateau, le plan, le bilan |
| [La ville et ses quartiers](https://github.com/sylvanoMTL/Board-Game-Test/wiki/La-ville-et-ses-quartiers) | Influence, constructions, 36 pouvoirs spéciaux |
| [Voix et argent](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Voix-et-argent) | Thèmes, meetings, donateurs |
| [Magouilles et justice](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Magouilles-et-justice) | Squelettes, scandales, police, prison |
| [Alliances et vote](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Alliances-et-vote) | Adjoints, deux tours, total final |
| [Conseils et questions](https://github.com/sylvanoMTL/Board-Game-Test/wiki/Conseils-et-questions) | Première partie, plusieurs façons de gagner |

**Un problème ?** Dans le jeu, cliquez sur **?** puis **Signaler un problème**, et joignez le fichier à un [message](https://github.com/sylvanoMTL/Board-Game-Test/issues). Il contient la version et le déroulement de la partie, sans les noms.

<details><summary><b>Pour les développeurs</b></summary>

| Dossier | Contenu |
|---|---|
| `core/` | Règles, robots, salons et tables. Du Rust pur, sans réseau |
| `server/` | Sert la page et relaie les messages (WebSocket) |
| `wasm/` | Le même moteur dans le navigateur, pour jouer en solo |
| `web/` | La page. Tous les mots sont dans `text.js` : une langue de plus, c’est une colonne de plus |

```sh
cargo run --release                               # jouer
cargo test --release -- --nocapture               # tests, et chiffres d’équilibrage
./build-solo.sh                                   # version solo en un seul fichier : dist/index.html
```

`build-solo.sh` demande `rustup target add wasm32-unknown-unknown`.

</details>
