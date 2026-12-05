<p align="center">
  <img src="docs/assets/header.svg" alt="Claudock: every Claude Code session at a glance, with notifications when one finishes or needs you" width="100%">
</p>

<h1 align="center">Claudock</h1>

<p align="center">
  <b>English</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <b>Every Claude Code session on your machine, at a glance.</b><br>
  A small Windows tray app that lists the Claude Code sessions running in your terminals, across
  all your accounts and config folders, Windows and WSL alike, and tells you the moment one
  finishes or stops to ask you something.
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest">Download</a> ·
  <a href="#features">Features</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="docs/">Documentation</a> ·
  <a href="#support">Support</a>
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest"><img src="https://img.shields.io/github/v/release/mathis-emaille/claudock?label=release" alt="Latest release"></a>
  <a href="https://github.com/mathis-emaille/claudock/releases"><img src="https://img.shields.io/github/downloads/mathis-emaille/claudock/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License AGPL-3.0"></a>
  <a href="https://paypal.me/MathisEma"><img src="https://img.shields.io/badge/PayPal-Support%20the%20project-00457C?logo=paypal&logoColor=white" alt="Support on PayPal"></a>
</p>

---

## Features

- **All your sessions in one list**: running, waiting for you, or done, with the session title,
  its folder, how long it has been in that state and a preview of Claude's last answer.
- **Notified when it matters**: a native notification when a session finishes (with how long it
  worked), and a notification that stays on screen when Claude stops to ask a question, request a
  permission or get a plan approved. Short, soft sounds, which you can turn off.
- **Windows and WSL**: sessions are found whether Claude Code runs in Windows or in any WSL
  distro, with nothing to configure.
- **Jump to the terminal**: click a session to bring its Windows Terminal tab to the front. Right
  click for more: copy the resume command, open the folder or VS Code, rename, pin, mute or hide.
- **Taskbar widget**: a slim always-on-top bar to place over your taskbar, or a small card, that
  unfolds on hover to show the details. Size, position, colours and content are all adjustable.
- **Usage stats**: sessions, active time, tokens and what your usage would cost at API prices,
  per model and per project, with the hours and days you work the most.
- **Light and private**: a few MB, no account, no cloud. It only reads the files Claude Code
  already writes on your disk. Updates itself.

## Installation

Download `Claudock_x.y.z_x64-setup.exe` from the
[latest release](https://github.com/mathis-emaille/claudock/releases/latest) and run it.

Requirements: Windows 10 or 11, and [Claude Code](https://docs.claude.com/en/docs/claude-code) in
Windows or in WSL. The app updates itself. Available in English, French, Spanish, German, Portuguese and Chinese.

## How it works

Claude Code keeps one small JSON file per session with its status (`busy`, `idle`, `waiting`...).
Claudock reads these files for every config folder it finds, drops the ones whose process has
exited, and watches status changes to send notifications. Nothing is sent to Claude, and Claude
Code itself is never modified.

More in [`docs/architecture.md`](docs/architecture.md).

## Build from source

```
src/          Interface (HTML, CSS and JavaScript, no build step)
src-tauri/    Desktop app (Tauri 2, Rust)
docs/         Technical documentation
```

Requirements (Windows): Rust (MSVC toolchain), Node 20+ and the Visual Studio C++ build tools.

```powershell
npm install
npm run dev       # development
npm run build     # NSIS installer
```

Code checks and project layout: [`docs/building.md`](docs/building.md) and
[`docs/architecture.md`](docs/architecture.md).

## Platforms

| System | Status |
|---|---|
| Windows 10 / 11, sessions in Windows and WSL | Supported |
| Linux | Session list and notifications should work, not tested yet |
| macOS | Not supported yet |

## FAQ

### Is Claudock free?

Yes. Claudock is free and open source (AGPL-3.0), with no account and no subscription.

### Is it an official Anthropic tool?

No. Claudock is an independent project, not affiliated with Anthropic. It only reads files that
Claude Code writes on your disk.

### Does it see what I type or what Claude writes?

It reads the end of each session's local transcript to show its title and a preview of Claude's
last answer, on your machine only. None of it leaves your PC.

### Which terminals can it bring to the front?

Windows Terminal, tab included. For sessions in other terminals or in the VS Code integrated
terminal, Claudock brings the matching window to the front.

### Is my data collected?

Only a small usage ping, which you can turn off. It only helps me know whether the app is actually
used. Twice a day, Claudock sends the app version, the interface language and a random id
generated at installation. Nothing about your sessions, code or account, and no IP address is
stored. To turn it off: Settings > System > Send usage statistics.

## Contributing

Issues and pull requests are welcome. Start with [`docs/architecture.md`](docs/architecture.md) for
a map of the code.

## Support

Claudock is free and open source. If it saves you time, you can support its development on
[PayPal](https://paypal.me/MathisEma), or simply star the repository. Thank you!

## Acknowledgements

[Tauri](https://tauri.app) · [Claude Code](https://docs.claude.com/en/docs/claude-code)

## License

Claudock is licensed under the [GNU AGPL-3.0](LICENSE). You can use, modify and share it. Any
modified version you distribute, or run as a network service, must be published under the same
license with its source code.

The Claudock name and logo are not covered by this license. Claude is a trademark of Anthropic.
