# Horizon Offline

**Horizon (Minecraft: Java Edition 26.3 rewritten in Rust) without a Microsoft account.** This is a fork of [horizon-rust/horizon](https://github.com/horizon-rust/horizon) whose launcher has no Microsoft sign-in at all and plays offline under a nickname you choose. Game builds, the mod SDK and the mod registry come from Horizon's official signed lists, so mods install and run exactly as in normal Horizon.

**Download (Windows):** [horizon-launcher-setup.exe](https://github.com/MrSusanin/Horizon-Offline/releases/latest/download/horizon-launcher-setup.exe) · [horizon-launcher-windows-x64.zip](https://github.com/MrSusanin/Horizon-Offline/releases/latest/download/horizon-launcher-windows-x64.zip) · Linux/macOS: `curl -fsSL https://github.com/MrSusanin/Horizon-Offline/releases/latest/download/install.sh | sh`

## What it is

- **No Microsoft account, no sign-in.** The launcher has no OAuth, Xbox Live or Minecraft-services code, no owner gate and no Microsoft token storage. On first start it uses the offline profile `Player`; rename it in Settings → Profile.
- **Mods work like in normal Horizon.** The launcher installs Horizon's official signed game builds (Nightlies), reads Horizon's official signed mod registry list, and builds native mods with Horizon's official SDK releases for those exact builds. Content mods (`.hmod`), native mods (compiled locally by the launcher), resource packs, shader packs, data packs and modpacks all work as upstream. Browse Mods is not empty: the registry index is read through the signed `dist` list, not through the retired direct index URL.
- **Your own Minecraft 26.3 files.** There is no download from Mojang. Press **Prepare**: the launcher finds your `26.3.jar` and libraries in the folders of the official launcher, TLauncher, Prism, MultiMC, Modrinth, AstralRinth, ATLauncher, GDLauncher, Dawn, SKLauncher or CurseForge, or pick the folder / the `26.3.jar` yourself (Settings → Play page → Minecraft folder / Minecraft jar, or the folder menu on Home). It needs Java 25, which the launcher finds or downloads.
- **Your own skin and cape (kept for the game).** Settings → Profile: choose a 64×64 (or 64×32) skin PNG (classic or slim arms) and a 64×32 cape PNG. The launcher keeps them and hands them to the game (`HORIZON_OFFLINE_SKIN`, `HORIZON_OFFLINE_SKIN_MODEL`, `HORIZON_OFFLINE_CAPE`). Horizon's official game builds, which this launcher installs so that mods work exactly as upstream, currently draw the default skin for an offline profile; capes aren't drawn yet.
- **Windows system proxy.** If Windows has a system proxy turned on (Internet Settings → Proxy), the launcher uses it for requests that don't use the direct route well, such as Horizon's release lists; a proxy set in Settings → Network still wins.
- **Offline servers.** Any server with `online-mode=false` works; invite codes (Friends) and LAN too. Online-mode servers (Hypixel and the like) check a Minecraft licence with Mojang and won't accept an offline player.
- **No self-update.** Upstream launcher builds would bring the Microsoft account back, so this launcher never replaces itself. A new version is installed by running the new installer again; worlds and settings stay.
- **Updates of the game come from Horizon's signed lists**, the same ones the official launcher uses, so a fresh Nightly or a new mod SDK is offered as soon as Horizon publishes it.

Not affiliated with Mojang, Microsoft or the Horizon authors. No Minecraft files are included: the game needs your own copy of Minecraft: Java Edition 26.3. Horizon's code is LGPL-3.0-or-later (see `LICENSE`); this fork's source is this repository.

## Install

### Windows

1. Download `horizon-launcher-setup.exe` and run it (if Windows says "Windows protected your PC", click **More info → Run anyway**: the file isn't code-signed). It installs for the current user and creates the shortcuts.
   Or unpack `horizon-launcher-windows-x64.zip` anywhere and run `horizon-launcher.exe`.
   Or one line in PowerShell: `irm https://github.com/MrSusanin/Horizon-Offline/releases/latest/download/install.ps1 | iex`
2. **Have Minecraft 26.3.** Start version **26.3** once in any launcher (official, TLauncher, Prism…) until the main menu, so its jar, libraries and assets are on disk.
3. Open the launcher, press **Play** (or **Prepare**) on the Horizon instance. The first preparation builds textures and sounds from your Minecraft files and takes a few minutes.
4. Press **Play**.

The launcher data folder is the same as Horizon's (`%APPDATA%\horizon-launcher`), so worlds, instances and mods are shared with an official Horizon install.

### Linux and macOS

```
curl -fsSL https://github.com/MrSusanin/Horizon-Offline/releases/latest/download/install.sh | sh
```

Then start it with `horizon-launcher`.

## Mods

- **Browse Mods** and the Mods page work as in normal Horizon: content mods install into the instance and update; native code mods are downloaded as source `.hmod` packages and built by the launcher with the official mod SDK for the exact installed build (Horizon's managed Rust toolchain is downloaded on first build). Turning on native code asks for consent first.
- Mod files come from the registry's GitHub releases; the registry index is read through Horizon's signed registry list.
- If a mod has no build for your installed Nightly yet, Horizon's official list offers the newest Nightly and its SDK together.
- **Native mods pinned to an older official build.** A native mod that needs an older Horizon build can be built against that build's official `sdk-<commit>` release: set `HORIZON_OFFLINE_BUILD_REVISION=<40-hex commit>` and point `HORIZON_SDK_BASE` at the official releases (`https://github.com/horizon-rust/horizon/releases/download`), then run `horizon-launcher native-build --instance <name> --version <installed base version> --trust-native-code`. The compiled version (`native-<commit>-…`) uses that SDK's runtime and is selected for the instance; for example Carry On 0.3.0 pins `dd67b76…`, whose SDK is still published on GitHub.

## Building from source

The launcher is a separate Cargo workspace in `launcher/`:

```
cd launcher
cargo build --release --locked
```

Windows needs the Visual Studio C++ build tools and the Windows SDK's `fxc.exe` (present on GitHub's `windows-latest` runners, where `.github/workflows/launcher.yml` builds the releases). Linux needs `libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan-dev libasound2-dev libudev-dev patchelf`. The fork's releases are built by the `launcher` workflow (manual dispatch with a version, or a `launcher@X.Y.Z` tag).

## Credits

The game and nearly all of the code are [Horizon](https://github.com/horizon-rust/horizon) by Ludovic Marie and the Horizon contributors (LGPL-3.0-or-later, see `LICENSE`). This fork changes the launcher: offline profile instead of Microsoft accounts (`launcher/src/account.rs`, `skins.rs`, `glass_account.rs`), own jar/folder preparation (`launcher/src/sources.rs`, `backend.rs`), no Mojang downloads, no launcher self-update, and the fork's own release workflow. The earlier offline fork by gerdaroot (Horizon Offline Launcher) informed the offline profile and jar-picker behaviour.
