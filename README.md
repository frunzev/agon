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

- Agents work in small virtual machines that see nothing of your computer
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
- [Docker Sandboxes](https://docs.docker.com/ai/sandboxes/) (`sbx`, no Docker
  account needed) on the computers that run agents. On a Mac it needs an Apple
  chip and macOS 14+: `brew trust docker/tap && brew install docker/tap/sbx`
- Only for agents outside the sandbox, which is dangerous: Claude Code or Codex
  on the computer, and on Linux also bubblewrap and socat

To build it:

- Rust 1.91+ and Flutter 3.47 (Flutter 3.48 renamed the window classes that
  the app uses)
- **macOS:** Xcode
- **Linux:** development packages of GTK 3, Ayatana AppIndicator 3, AT-SPI 2,
  X11 and libsecret
- **Android:** NDK, `cargo-ndk` and JDK 17

## Tech stack

| Part | Made with |
| --- | --- |
| App | Flutter and Dart |
| Server and device programs | Rust with Tokio and Axum |
| Links between devices | QUIC with TLS 1.3 (Quinn, rustls); between networks, iroh carries only sealed packets |
| Keys | Secure Enclave, Keychain, Secret Service, Keystore |
| Sandbox for agents | Docker Sandboxes: one small virtual machine for each task |
| Requirements and tests | Gherkin and property tests |

## Folders

```text
src/modules/          tasks, workflows, projects, agents, devices, workspaces
src/modules/<module>/ api.rs, features/, shared/, tests/
src/modules/ui/       the Flutter app; lib/features/<module>/<feature>/, lib/features/main_window/ and lib/shared/
src/shared/           small basics that everyone uses, with secure_enclave/ and gherkin/
src/start/server/     starts the server program
src/start/device/     starts the device program; ffi/ is the library for the app
requirements/         requirements that no single feature holds
```

A module calls another module only through its `api.rs`, in the app through its
`api.dart`. `src/shared` imports no module, and no module imports `src/start`.

A file of the app lies in `lib/shared` only when two modules, or a module and
the main window, use it, and in `lib/features/<module>/shared` only when two
features of that module use it.

## Build it

On macOS:

```sh
git clone https://github.com/frunzev/agon.git
cd agon
sh scripts/build-rust-macos.sh
cd src/modules/ui
flutter run -d macos
```

On Linux, use `build-rust-linux.sh` and `flutter run -d linux`. For a
connected Android phone, use `build-rust-android.sh` and `flutter run`.

## License

[MIT](LICENSE)
