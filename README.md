# Desktop Migu

**English** · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

<img align="right" src="web/public/images/still.png" alt="Migu sitting down" width="160">

Meet **Migu**, a 3D desktop pet who swings from your cursor and perches on the edges of your windows. Desktop Migu is an unofficial Hatsune Miku fan project built with Rust and wgpu.

Shake your cursor from side to side two or three times. When Migu runs over and grabs it with both hands, give her a gentle swing. If you swing too hard and she starts to sulk, try patting her head.

## Get started

This is [deckeu’s fork](https://github.com/deckeu/desktop-migu) of [Desktop Migu](https://github.com/mercen-lee/desktop-migu). It adds smooth rendering up to 120 FPS, an adjustable frame rate, a choice of graphics card and a shortcut past the tutorial.

- **[Windows x64](https://github.com/deckeu/desktop-migu/releases/latest/download/Desktop-Migu-Windows-x64.zip)** — Unzip the archive and open `Desktop Migu.exe`.
- **[Linux x64](https://github.com/deckeu/desktop-migu/releases/latest/download/Desktop-Migu-Linux-x64.tar.gz)** — Extract the archive and run `./migu`. Run `./install.sh` from the extracted directory to add it to your application menu.

On first launch, follow the tutorial or click **Skip tutorial** in the upper right. **Esc** also skips it. To replay it, launch with `--tutorial`.

Open the tray icon and choose **Settings → Frame rate**. Pick 20, 24, 30, 40, 60 or 120 FPS. The change applies to all active pets and persists across launches. The default is 120 FPS. Lower settings reduce rendering work while movement and voice timing stay on the same clock. Actual presentation depends on your display and GPU.

On a computer with more than one graphics card, choose the one that draws her under **Settings → GPU**. The change applies to all active pets right away and persists across launches. **Automatic**, the default, picks the card that drives the screen on Windows and the one that uses the least power elsewhere. If the chosen card is missing, Automatic takes over until it is back.

### Updates

Download updates from [this fork’s releases](https://github.com/deckeu/desktop-migu/releases). These builds use the same settings and install paths as upstream. Quit the running app before replacing it. The translated guides and upstream packaging instructions below describe the original project.

## Playing with Migu

| What you want to do | How to do it |
| --- | --- |
| Invite a friend | Launch the app again for each extra Migu. When two rest near each other on the same screen, they sometimes wave to each other. |
| Send one home | **Send One Home** appears in the tray when you have at least two. The last one to arrive goes home first. **Quit Migu** sends everyone home. |
| Give her a swing | Shake the cursor to call her, then move it gently from side to side once she grabs on. Click to let her drop. |
| Move to another monitor | Pick her up and drag her across. She can also cross screens while hanging from your cursor. |
| Sit on a window | Let go when her feet are just above the top edge. She moves with the window. |
| Change her size | Choose 50%, 100%, 150% or 200% under **Settings → Size** in the menu bar or tray. |
| Start at login | Turn on **Settings → Start on login**. Turn it off to stop launching at your next login. |
| Cheer her up | Move the cursor back and forth in short strokes over her head. |
| Mute or quit | Turn off **Settings → Sound effects** or choose **Quit Migu**. |

On macOS, Windows and X11, Migu starts on the monitor you last carried her to, or on your primary monitor if that one is disconnected. If you disconnect her monitor, she moves to a remaining screen. On Wayland, the compositor chooses the display.

All the Migus share a single tray icon, size and sound settings. Quit and reopen the app to start with one Migu at your last chosen size. The tutorial uses the default size so the instructions stay visible. In windowed mode, press `S` to cycle through the four sizes.

**Start on login** is off by default and applies to your account only. On Linux it controls the same XDG autostart entry as the installer’s `--autostart` option. If you added a startup command directly to your compositor configuration, remove it there.

In desktop mode, Migu reads the cursor position, window positions and stacking order. She never captures window contents or saves window titles. Movement and audio playback run locally.

## Build from source

Install [Rust and Cargo](https://rustup.rs/), then run the following command from the repository root. The executable includes the model and all 154 voice clips.

```sh
cargo run --release --locked
```

Append `-- --windowed` to keep Migu in a window or `-- --tutorial` to replay the tutorial. Run the tests with `cargo test --release --locked`.

| Platform | Requirements |
| --- | --- |
| macOS | The packaging script builds for your Mac’s architecture. The website offers a build for Apple silicon. |
| Windows | Desktop mode requires DirectX 12. |
| Linux | Install the ALSA and Wayland/X11 development libraries. See the Fedora instructions below. |

### Running on Fedora

To build on Fedora, install Rust 1.90 or later with [rustup](https://rustup.rs/) and install these packages.

```sh
sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel wayland-devel \
  libxkbcommon-devel libX11-devel
sudo dnf install mesa-vulkan-drivers vulkan-loader pipewire-alsa
```

Build and install for your user account from the repository root.

```sh
cargo build --release --locked
tools/install-linux.sh --skip-build
```

If you’re using a release archive, install the runtime libraries first.

```sh
sudo dnf install libwayland-client libwayland-cursor libwayland-egl \
  libxkbcommon libX11 alsa-lib mesa-vulkan-drivers vulkan-loader pipewire-alsa
```

`tools/install-linux.sh` puts the executable in `~/.local/bin/migu` and the `.desktop` file and icons under `~/.local/share`. Pass `--autostart` to start Migu when you log in. If you run niri on its own, you can also add `spawn-at-startup "migu"` to `~/.config/niri/config.kdl`. On Hyprland, use `exec-once = migu` in `hyprland.conf`. Archives built with `tools/package-linux.sh` include `./install.sh`, which accepts the same options.

#### Calling Migu on Wayland

On niri, Migu can read the real pointer position through `ext-image-copy-capture` cursor sessions when all active displays are available. This requires no input device permissions and captures no screen contents. Migu stays on the display where she appeared. When exact tracking is unavailable on Wayland, she uses relative mouse or touchpad movement to detect shakes. This estimate can drift. Clicks and pats still use only the input Wayland delivers over Migu.

- Run `migu --check-input` to see which pointing devices are available for the relative-movement fallback. You can still interact directly with Migu without extra permissions.
- The installer’s optional `--input-access` flag uses administrator privileges to install `/etc/udev/rules.d/70-migu-mouse.rules`. Install it only when Migu cannot get global cursor coordinates. The rule covers mice, pointing sticks and touchpads that aren’t classified as keyboards. The app also excludes composite devices with keyboard keys.
- **Device permissions matter.** systemd’s `uaccess` grants the active user read and write access to those devices. Migu opens them read-only, but other programs running under the same account can use those permissions too.
- To remove the rule, quit Migu and run the installer with `--remove-input-access`. If access persists, reconnect the device or restart your system, then check again with `migu --check-input`.

#### Migu on GNOME Wayland

GNOME doesn’t tell apps where the cursor and other windows are, so Migu needs a small Shell extension. Install the app, run this from the repository root, then log out and back in. In a release archive, run `./install-gnome.sh` instead. It targets GNOME 46 or later.

```sh
tools/install-gnome.sh
```

Turn the extension on to call Migu and off to send her away. If she’s already playing in a window, she moves to the desktop with everyone she’s with. To start her at login, turn that on in her menu. Her menu appears in the GNOME top bar. Launch with `--windowed` to keep Migu in a window independent of the extension. The extension reports only cursor and window positions and whether the primary mouse button is down, never titles or contents. It answers only the installed app, so a build that isn’t installed opens in a window. This isn’t a complete barrier against other programs running as the same user.

The app updater doesn’t update the extension. To update it, run the installer from the new release and log out and back in. If you change the display scale and dragging or sitting on windows stops lining up, restart Migu.

Linux desktop features depend on your compositor.

| Session | Desktop support |
| --- | --- |
| niri | Migu uses a wlr-layer-shell overlay and reads window positions and open/close events through niri IPC. She uses cursor sessions when available. Otherwise, calling her over an empty desktop needs pointing device access. |
| Hyprland | Full desktop support. Migu uses wlr-layer-shell and Hyprland IPC to track windows, global cursor coordinates and full-screen state. |
| KDE Plasma 6 on Wayland | Full desktop support, including standing on panels. A KWin script reads window positions and global cursor coordinates while Migu is running. |
| GNOME on Wayland | Runs on Xwayland beside a Shell extension that reads window positions and global cursor coordinates. The extension also calls Migu and sends her away. Without it, she opens in a window. |
| X11 | Requires a compositor and an EWMH-compatible window manager. |
| Other Wayland sessions | With wlr-layer-shell, Migu plays on the floor and stays clear of space reserved for panels. She can respond to shakes over an empty desktop with pointing device access, but cannot read window positions or global cursor coordinates. Without wlr-layer-shell, she opens in a window. |

On X11, transparent windows can disappear with Mesa’s software Vulkan driver (lavapipe) before version 24.0.2. The app switches to OpenGL automatically in that case. Fedora users need `mesa-libEGL` and `mesa-dri-drivers` for this fallback.

If the graphics driver cannot provide a transparent surface, Migu opens in a regular window. Launching again adds another window to the same session. To see the graphics backend and supported alpha modes, start the first copy with `MIGU_TRACE=1 ./migu`.

The tray icon appears in panels and shells that support StatusNotifierItem over D-Bus, including Noctalia and Waybar. Migu keeps running even without a tray.

### Web demo

The site uses Astro and WebAssembly. Install Node.js 24 and Rust, then run these commands from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.122 --locked
npm --prefix web ci
npm --prefix web run dev
```

Open the [local site](http://localhost:4321/). Edit [the translations](web/words.json) for the four language versions. Run `tools/web.sh` to build the site in `dist/site/`. The website uses Google Tag Manager.

## Releases and deployment

- Push a tag such as `v1.2.3` to run the [release workflow](.github/workflows/release.yml). It builds macOS arm64, Windows x64 and Linux x64 archives using the version in the tag and publishes them to GitHub Releases. If you publish a stable release in GitHub’s UI, the workflow adds missing files and leaves existing ones in place.
- The website links to the release GitHub marks as latest. Keep archive names consistent with the [download links](web/src/site.js).
- The [website workflow](.github/workflows/web.yml) runs after a release or when site or demo changes reach `main`. It deploys the latest `main` to Vercel once the latest stable release includes both ZIP files and the Linux tar.gz archive.

For the initial setup, set the Vercel project root to the repository root and connect `migu.mercen.net`. Add `VERCEL_TOKEN`, `VERCEL_ORG_ID` and `VERCEL_PROJECT_ID` as secrets in the GitHub `Release` environment. The [Vercel configuration](vercel.json) disables automatic Git deployments to avoid duplicate builds.

### Signing updates

1. Create a dedicated OpenSSH Ed25519 key pair. Set the GitHub Actions repository variable `MIGU_UPDATE_PUBLIC_KEY` to the single public key line (`ssh-ed25519 …`). The build embeds this key in the app.
2. Restrict the `UpdateSigning` environment to release tags and designate a reviewer. Store the private key in the environment secret `MIGU_UPDATE_SIGNING_KEY`. Use a dedicated key without a passphrase for unattended signing. Keep the private key out of the repository.
3. When the build is ready, check the tag and commit in GitHub Actions. Click [**Review deployments**](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/review-deployments), select `UpdateSigning` and click **Approve and deploy**. A separate job signs each archive using its version and file name. For example, the macOS archive for `v1.2.3` uses `desktop-migu/v1.2.3/Desktop-Migu-macOS-arm64.zip`. The workflow publishes each archive with its `.sig` file.

Users must install the first version containing the trusted public key manually. Builds without the key offer manual downloads only. If you change the signing key, apps that trust the old key cannot install updates signed by the new one.

## Credits and licensing

Design by **Yomene** · [X](https://x.com/vocaloid_x39) · [Instagram](https://www.instagram.com/yomene_39/)

3D model by **BlueCu** · [X](https://x.com/B1ue_save)

Hatsune Miku © Crypton Future Media, INC. 2007 · [Piapro Character License](https://piapro.jp/license/pcl/summary)

The [MIT License](LICENSE) covers the source code only. See [credits and usage terms](CREDITS.md) for the assets.
