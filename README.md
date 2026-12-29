<p align="center">
  <img src="docs/logo.svg" width="112" height="112" alt="The Agon logo">
</p>

<h1 align="center">Agon</h1>

<p align="center"><b>Effective agents orchestration</b></p>

<p align="center">
  <a href="https://frunzev.github.io/agon/"><b>frunzev.github.io/agon</b></a>
</p>

<p align="center">
  <a href="https://github.com/frunzev/agon/releases">Downloads</a> ·
  <a href="#requirements">Requirements</a> ·
  <a href="#tech-stack">Tech stack</a> ·
  <a href="#build-it">Build it</a>
</p>

> [!NOTE]
> Agon is in beta and still changing.

Tell Agon what you want done. It puts Claude Code and Codex to
work on your own computers, and you watch every step.

<p align="center">
  <img src="https://frunzev.github.io/agon/pictures/tasks-with-agon.png"
    alt="The task list of Agon with the chat open">
</p>

## The problem

Running one agent is easy. Running many, on several computers, is not. Agon
tries to fix that:

- **Effective agents orchestration:** one agent leads all the others.
- **Effective graph engineering:** big work is a graph of steps, not one
  prompt.
- **Metadata everywhere:** save skills, rules and workflows once, use them on
  every computer.
- **One place:** Claude Code and Codex, from your computer or
  phone.

## Features

- "Ask me" mode: nothing is pushed until you approve it
- Encrypted links between your devices, on any network
- Every change as a live line diff
- Jobs that repeat every hour, night or week
- A terminal on every computer that runs agents
- Backups that take over when the server stops

## Requirements

To use it:

- macOS 13+, a Linux desktop, or Android 7+ (64-bit ARM) as a remote
- An internet connection, for devices on different networks
- Claude Code or Codex on the computers that run agents
- Docker or Podman, only to run agents in containers
- **Linux:** bubblewrap and socat, to run agents straight on the computer

To build it:

- Rust 1.91+ and Flutter 3.47 (Flutter 3.48 renamed the window classes that
  the app uses)
- **macOS:** Xcode
- **Linux:** development packages of GTK 3, Ayatana AppIndicator 3, AT-SPI 2,
  X11 and libsecret
- **Android:** NDK, `cargo-ndk` and JDK 17

## Tech stack

| Part | Folder | Made with |
| --- | --- | --- |
| App | `src/ui` | Flutter and Dart |
| Business modules | `src/modules` | Rust |
| Core, server and runners | `src/core`, `src/server`, `src/node`, `src/runner`, `src/hub` | Rust with Tokio and Axum |
| Links between devices | `src/p2p` | QUIC with TLS 1.3 (Quinn, rustls); between networks, iroh carries only sealed packets |
| Keys | `src/shared`, `src/security`, `src/secure_enclave` | Secure Enclave, Keychain, Secret Service, Keystore |
| Containers for agents | `runner-image` | Docker or Podman |
| Requirements and tests | `requirements`, `src/modules/*/features` | Gherkin and property tests |

## Build it

On macOS:

```sh
git clone https://github.com/frunzev/agon.git
cd agon
sh scripts/build-rust-macos.sh
cd src/ui
flutter run -d macos
```

On Linux, use `build-rust-linux.sh` and `flutter run -d linux`. For a
connected Android phone, use `build-rust-android.sh` and `flutter run`.

## License

[MIT](LICENSE)
