<p align="center">
  <img src="docs/assets/header.fr.svg" alt="Claudock : toutes les sessions Claude Code d'un coup d'œil, avec une notification quand l'une termine ou a besoin de toi" width="100%">
</p>

<h1 align="center">Claudock</h1>

<p align="center">
  <a href="README.md">English</a> ·
  <b>Français</b> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <b>Toutes les sessions Claude Code de ta machine, d'un coup d'œil.</b><br>
  Une petite app Windows dans la zone de notification qui liste les sessions Claude Code ouvertes
  dans tes terminaux, sur tous tes comptes et dossiers de config, sous Windows comme dans WSL, et
  te prévient dès que l'une termine ou s'arrête pour te poser une question.
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest">Télécharger</a> ·
  <a href="#fonctionnalités">Fonctionnalités</a> ·
  <a href="#compiler-depuis-les-sources">Compiler</a> ·
  <a href="docs/">Documentation</a> ·
  <a href="#soutenir">Soutenir</a>
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest"><img src="https://img.shields.io/github/v/release/mathis-emaille/claudock?label=release" alt="Dernière version"></a>
  <a href="https://github.com/mathis-emaille/claudock/releases"><img src="https://img.shields.io/github/downloads/mathis-emaille/claudock/total" alt="Téléchargements"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 et 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="Licence AGPL-3.0"></a>
  <a href="https://paypal.me/MathisEma"><img src="https://img.shields.io/badge/PayPal-Soutenir%20le%20projet-00457C?logo=paypal&logoColor=white" alt="Soutenir sur PayPal"></a>
</p>

---

## Fonctionnalités

- **Toutes tes sessions dans une seule liste** : en cours, en attente de toi ou terminées, avec le
  titre de la session, son dossier, depuis combien de temps elle est dans cet état et un aperçu de
  la dernière réponse de Claude.
- **Prévenu quand ça compte** : une notification native quand une session termine (avec sa durée),
  et une notification qui reste à l'écran quand Claude s'arrête pour poser une question, demander
  une autorisation ou faire valider un plan. Des sons courts et doux, que tu peux couper.
- **Windows et WSL** : les sessions sont trouvées que Claude Code tourne sous Windows ou dans
  n'importe quelle distro WSL, sans rien configurer.
- **Retour direct au terminal** : clique sur une session pour ramener son onglet Windows Terminal
  au premier plan. Clic droit pour le reste : copier la commande de reprise, ouvrir le dossier ou
  VS Code, renommer, épingler, couper les notifications ou masquer.
- **Widget sur la barre des tâches** : une barre fine toujours au premier plan à poser sur ta barre
  des tâches, ou une petite carte, qui se déplie au survol pour montrer le détail. Taille,
  position, couleurs et contenu sont réglables.
- **Statistiques** : sessions, temps actif, tokens et ce que ton usage coûterait au prix de
  l'API, par modèle et par projet, avec les heures et les jours où tu travailles le plus.
- **Léger et privé** : quelques Mo, sans compte ni cloud. L'app lit seulement les fichiers que
  Claude Code écrit déjà sur ton disque. Elle se met à jour toute seule.

## Installation

Télécharge `Claudock_x.y.z_x64-setup.exe` depuis la
[dernière version](https://github.com/mathis-emaille/claudock/releases/latest) et lance-le.

Prérequis : Windows 10 ou 11, et [Claude Code](https://docs.claude.com/en/docs/claude-code) sous
Windows ou dans WSL. L'app se met à jour toute seule. Disponible en anglais, français, espagnol,
allemand, portugais et chinois.

## Comment ça marche

Claude Code tient un petit fichier JSON par session avec son état (`busy`, `idle`, `waiting`...).
Claudock lit ces fichiers pour chaque dossier de config trouvé, écarte ceux dont le processus s'est
arrêté et suit les changements d'état pour envoyer les notifications. Rien n'est envoyé à Claude,
et Claude Code n'est jamais modifié.

Plus de détails dans [`docs/architecture.md`](docs/architecture.md).

## Compiler depuis les sources

```
src/          Interface (HTML, CSS et JavaScript, sans étape de build)
src-tauri/    App de bureau (Tauri 2, Rust)
docs/         Documentation technique
```

Prérequis (Windows) : Rust (toolchain MSVC), Node 20+ et les outils de build C++ de Visual Studio.

```powershell
npm install
npm run dev       # développement
npm run build     # installeur NSIS
```

Vérifications du code et organisation du projet : [`docs/building.md`](docs/building.md) et
[`docs/architecture.md`](docs/architecture.md).

## Plateformes

| Système | État |
|---|---|
| Windows 10 / 11, sessions sous Windows et WSL | Supporté |
| Linux | Liste des sessions et notifications devraient marcher, pas encore testé |
| macOS | Pas encore supporté |

## FAQ

### Claudock est-il gratuit ?

Oui. Claudock est gratuit et open source (AGPL-3.0), sans compte ni abonnement.

### Est-ce un outil officiel d'Anthropic ?

Non. Claudock est un projet indépendant, non affilié à Anthropic. Il lit seulement des fichiers que
Claude Code écrit sur ton disque.

### Voit-il ce que je tape ou ce que Claude écrit ?

Il lit la fin du transcript local de chaque session pour afficher son titre et un aperçu de la
dernière réponse de Claude, uniquement sur ta machine. Rien ne quitte ton PC.

### Quels terminaux peut-il ramener au premier plan ?

Windows Terminal, onglet compris. Pour les sessions dans d'autres terminaux ou dans le terminal
intégré de VS Code, Claudock ramène la fenêtre correspondante au premier plan.

### Mes données sont-elles collectées ?

Seulement un petit ping d'usage, que tu peux couper. Il me permet juste de savoir si l'app est
vraiment utilisée. Deux fois par jour, Claudock envoie la version de l'app, la langue de
l'interface et un identifiant aléatoire généré à l'installation. Rien sur tes sessions, ton code ou
ton compte, et aucune adresse IP n'est conservée. Pour le couper : Réglages > Système > Envoyer des statistiques d'usage.

## Contribuer

Les issues et pull requests sont les bienvenues. Commence par
[`docs/architecture.md`](docs/architecture.md) pour une carte du code.

## Soutenir

Claudock est gratuit et open source. S'il te fait gagner du temps, tu peux soutenir son
développement sur [PayPal](https://paypal.me/MathisEma), ou simplement mettre une étoile au dépôt.
Merci !

## Remerciements

[Tauri](https://tauri.app) · [Claude Code](https://docs.claude.com/en/docs/claude-code)

## Licence

Claudock est distribué sous [licence GNU AGPL-3.0](LICENSE). Tu peux l'utiliser, le modifier et le
partager. Toute version modifiée que tu distribues, ou que tu fais tourner comme service réseau,
doit être publiée sous la même licence avec son code source.

Le nom et le logo Claudock ne sont pas couverts par cette licence. Claude est une marque
d'Anthropic.
