<p align="center">
  <img src="docs/assets/header.de.svg" alt="Claudock: alle Claude Code-Sitzungen auf einen Blick, mit Benachrichtigung, sobald eine fertig ist oder dich braucht" width="100%">
</p>

<h1 align="center">Claudock</h1>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Deutsch</b> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <b>Alle Claude Code-Sitzungen auf deinem Rechner, auf einen Blick.</b><br>
  Eine kleine Windows-Tray-App, die die Claude Code-Sitzungen in deinen Terminals auflistet, über
  alle Konten und Konfigurationsordner hinweg, unter Windows wie in WSL, und dir sofort Bescheid
  gibt, wenn eine fertig ist oder anhält, um dich etwas zu fragen.
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest">Download</a> ·
  <a href="#funktionen">Funktionen</a> ·
  <a href="#aus-dem-quellcode-bauen">Bauen</a> ·
  <a href="docs/">Dokumentation</a> ·
  <a href="#unterstützen">Unterstützen</a>
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest"><img src="https://img.shields.io/github/v/release/mathis-emaille/claudock?label=release" alt="Latest release"></a>
  <a href="https://github.com/mathis-emaille/claudock/releases"><img src="https://img.shields.io/github/downloads/mathis-emaille/claudock/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License AGPL-3.0"></a>
  <a href="https://paypal.me/MathisEma"><img src="https://img.shields.io/badge/PayPal-Projekt%20unterst%C3%BCtzen-00457C?logo=paypal&logoColor=white" alt="Auf PayPal unterstützen"></a>
</p>

---

## Funktionen

- **Alle Sitzungen in einer Liste**: laufend, wartend oder fertig, mit Sitzungstitel, Ordner, der
  Dauer im aktuellen Zustand und einer Vorschau von Claudes letzter Antwort.
- **Benachrichtigt, wenn es zählt**: eine native Benachrichtigung, wenn eine Sitzung fertig ist
  (mit ihrer Arbeitsdauer), und eine Benachrichtigung, die auf dem Bildschirm bleibt, wenn Claude
  anhält, um eine Frage zu stellen, eine Berechtigung anzufragen oder einen Plan freigeben zu
  lassen. Kurze, sanfte Töne, die sich abschalten lassen.
- **Windows und WSL**: Sitzungen werden gefunden, egal ob Claude Code unter Windows oder in einer
  WSL-Distribution läuft, ganz ohne Konfiguration.
- **Direkt zum Terminal**: ein Klick auf eine Sitzung holt ihren Windows Terminal-Tab nach vorne.
  Rechtsklick für mehr: Resume-Befehl kopieren, Ordner oder VS Code öffnen, umbenennen, anheften,
  stummschalten oder ausblenden.
- **Taskleisten-Widget**: eine schmale, immer sichtbare Leiste über der Taskleiste oder eine kleine
  Karte, die sich beim Darüberfahren aufklappt und die Details zeigt. Größe, Position, Farben und
  Inhalt sind anpassbar.
- **Leicht und privat**: ein paar MB, kein Konto, keine Cloud. Liest nur die Dateien, die Claude
  Code ohnehin auf deine Festplatte schreibt. Aktualisiert sich selbst.

## Installation

Lade `Claudock_x.y.z_x64-setup.exe` aus dem
[neuesten Release](https://github.com/mathis-emaille/claudock/releases/latest) herunter und führe
es aus.

Voraussetzungen: Windows 10 oder 11 und [Claude Code](https://docs.claude.com/en/docs/claude-code)
unter Windows oder in WSL. Die App aktualisiert sich selbst. Verfügbar auf Englisch,
Französisch, Spanisch, Deutsch, Portugiesisch und Chinesisch.

## So funktioniert es

Claude Code legt pro Sitzung eine kleine JSON-Datei mit ihrem Status an (`busy`, `idle`,
`waiting`...). Claudock liest diese Dateien in jedem gefundenen Konfigurationsordner, verwirft
die, deren Prozess beendet ist, und beobachtet Statuswechsel, um Benachrichtigungen zu senden.
Nichts wird an Claude gesendet, und Claude Code selbst wird nie verändert.

Mehr in [`docs/architecture.md`](docs/architecture.md).

## Aus dem Quellcode bauen

```
src/          Interface (HTML, CSS and JavaScript, no build step)
src-tauri/    Desktop app (Tauri 2, Rust)
docs/         Technical documentation
```

Voraussetzungen (Windows): Rust (MSVC-Toolchain), Node 20+ und die Visual Studio C++ Build Tools.

```powershell
npm install
npm run dev       # development
npm run build     # NSIS installer
```

Code-Prüfungen und Projektaufbau: [`docs/building.md`](docs/building.md) und
[`docs/architecture.md`](docs/architecture.md).

## Plattformen

| System | Status |
|---|---|
| Windows 10 / 11, Sitzungen in Windows und WSL | Unterstützt |
| Linux | Sitzungsliste und Benachrichtigungen sollten funktionieren, noch nicht getestet |
| macOS | Noch nicht unterstützt |

## FAQ

### Ist Claudock kostenlos?

Ja. Claudock ist kostenlos und Open Source (AGPL-3.0), ohne Konto und ohne Abo.

### Ist es ein offizielles Tool von Anthropic?

Nein. Claudock ist ein unabhängiges Projekt und nicht mit Anthropic verbunden. Es liest nur
Dateien, die Claude Code auf deine Festplatte schreibt.

### Sieht es, was ich tippe oder was Claude schreibt?

Es liest das Ende des lokalen Transkripts jeder Sitzung, um ihren Titel und eine Vorschau von
Claudes letzter Antwort anzuzeigen, nur auf deinem Rechner. Nichts davon verlässt deinen PC.

### Welche Terminals kann es nach vorne holen?

Windows Terminal, inklusive Tab. Bei Sitzungen in anderen Terminals oder im integrierten Terminal
von VS Code holt Claudock das passende Fenster nach vorne.

### Werden meine Daten gesammelt?

Nur ein kleiner Nutzungs-Ping, den du abschalten kannst. Er hilft mir nur zu wissen, ob die App
tatsächlich genutzt wird. Zweimal am Tag sendet Claudock die App-Version, die Sprache der
Oberfläche und eine bei der Installation erzeugte Zufalls-ID. Nichts über deine Sitzungen, deinen
Code oder dein Konto, und es wird keine IP-Adresse gespeichert. Zum Abschalten: Einstellungen > System > Nutzungsstatistiken senden.

## Mitwirken

Issues und Pull Requests sind willkommen. Einen Überblick über den Code gibt
[`docs/architecture.md`](docs/architecture.md).

## Unterstützen

Claudock ist kostenlos und Open Source. Wenn es dir Zeit spart, kannst du die Entwicklung über
[PayPal](https://paypal.me/MathisEma) unterstützen oder dem Repository einfach einen Stern geben.
Danke!

## Danksagungen

[Tauri](https://tauri.app) · [Claude Code](https://docs.claude.com/en/docs/claude-code)

## Lizenz

Claudock steht unter der [GNU AGPL-3.0](LICENSE). Du darfst es nutzen, verändern und teilen. Jede
veränderte Version, die du verbreitest oder als Netzwerkdienst betreibst, muss unter derselben
Lizenz samt Quellcode veröffentlicht werden.

Name und Logo von Claudock fallen nicht unter diese Lizenz. Claude ist eine Marke von Anthropic.
