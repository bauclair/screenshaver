# Screenshaver

<img width="128" height="128" alt="Screenshaver logo" src="https://github.com/user-attachments/assets/9ecad862-dbc8-446c-a3e4-48be86738df8" />

Screenshaver brings real-time OpenGL shader effects to the Linux desktop. It runs native GLSL and compatible Shadertoy and ISF shaders as screensavers, live wallpaper, or animated windows.

> [!NOTE]
> Screenshaver is currently **beta software**. The Stable channel is the recommended beta for most users. Features and compatibility may change before 1.0.

## Screenshaver, Effects Manager, and Maker

| Tool | What it does | Launch |
| --- | --- | --- |
| **Screenshaver** | Runs shaders on the desktop, with idle activation for screensavers and optional rotation through effects. Desktop integration depends on your Linux session. | `screenshaver` |
| **Effects Manager** | Organizes and previews shaders, assigns them to screensavers, wallpaper, or windows, and manages playlists. Tune rendering, textures, palettes, and post-processing per effect. | `screenshaver --effects` |
| **Maker** | Builds shaders visually by wiring reusable modules. Adjust parameters in a live preview, explore compositions with Shader Discovery, save editable projects, and export GLSL. | `screenshaver --maker` |

## Downloads

| Channel | What you get | Links |
| --- | --- | --- |
| **Stable** | The recommended beta source. Choose the tagged release to install a fixed version. | [Public Beta 1](https://github.com/bauclair/screenshaver/releases/tag/v0.5.7-beta.1) · [Stable source ZIP](https://github.com/bauclair/screenshaver/archive/refs/heads/stable.zip) |
| **Nightly** | The latest development source, which may include changes still being tested. | [Nightly branch](https://github.com/bauclair/screenshaver/tree/nightly) · [Nightly source ZIP](https://github.com/bauclair/screenshaver/archive/refs/heads/nightly.zip) |

## Install on Linux

With Git installed, clone the Stable branch, review the installer, and run it as your regular user. Use `--branch nightly` for the development channel or `--branch v0.5.7-beta.1` for Public Beta 1.

```bash
git clone --branch stable https://github.com/bauclair/screenshaver.git
cd screenshaver
less scripts/install-linux.sh
./scripts/install-linux.sh
```

After installation, launch Screenshaver from your application menu or use the commands above. See the [installation guide](INSTALL.md) for supported distributions, NixOS, manual builds, updates, and removal.

## Documentation

- **Screenshaver and Maker User Manual (PDF)** · [View on GitHub](https://github.com/bauclair/screenshaver/blob/main/docs/Screenshaver_and_Maker_User_Manual.pdf) · [Download PDF](https://raw.githubusercontent.com/bauclair/screenshaver/main/docs/Screenshaver_and_Maker_User_Manual.pdf)
- [Collecting Third-Party GL Shaders for Screenshaver](Collecting_GL_Shaders_for_Screenshaver.md)

For bug reports and feature requests, email [screenshaver@proton.me](mailto:screenshaver@proton.me). For a bug report, include the Screenshaver version, Linux distribution, desktop environment, and steps to reproduce it.

Screenshaver is open source under the [GNU General Public License v3](LICENSE).
