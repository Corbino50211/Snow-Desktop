# Snow Desktop for KDE Plasma / Manjaro

Requires **KDE Plasma 6, a Wayland session, and x86_64 Linux**. This package does not support Plasma X11. Select Plasma (Wayland) on the login screen if needed.

## Install
Download `Snow-Desktop-KDE-Flatpak-x86_64` from the successful **KDE Linux Flatpak** GitHub Actions run and extract the ZIP. In the extracted folder:

```sh
sudo pacman -S flatpak
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user ./Snow-Desktop-KDE-x86_64.flatpak
flatpak run io.github.Corbino50211.SnowDesktop
```

You can also launch **Snow Desktop** from KDE's application launcher. Click the snowflake in the system tray; enable **Accumulate** and **Snow on Windows**, choose Steady or Heavy, and leave Behind Windows off to see snow on window tops. Quit the older Snow Desktop or Snowhush before starting this version.

Use **Quit** in the tray to stop and unload its KWin helper. To start at login, add Snow Desktop under **KDE System Settings > Autostart**. The in-app autostart toggle is disabled inside Flatpak because writing to its sandbox would not create a working host autostart entry.

## Permissions and behavior
This is the native MIT-licensed Snowhush Linux implementation from commit `20261048b09f67d30dd07924ee115ca4d8a6252f`, adapted to the Snow Desktop identity and existing shared physics engine. Original license: `native/LICENSE`.

KWin loads a bundled script from `$XDG_RUNTIME_DIR/snow-desktop/kwin-script.js` while the app runs. The script reports window geometry and pointer position over the app's D-Bus service. The shared runtime directory lets KWin read the script outside the Flatpak sandbox. Layer-shell surfaces are identified by executable identity/app ID, not sandbox PID. KWin D-Bus permission is powerful and necessary for this integration; this package is not a claim of Flathub approval.

Other permissions cover Wayland, GPU rendering, the system tray, screen-lock state and power profiles. No network, whole-home, whole-session-bus, or host-command execution access is requested. Automatic wallpaper tint sampling is disabled in Flatpak to avoid granting host wallpaper-file access. Settings and logs stay under `~/.var/app/io.github.Corbino50211.SnowDesktop/`.

## Troubleshooting
- No snow on windows: verify Plasma 6 Wayland, check **Snow on Windows**, quit/relaunch from a terminal and inspect errors. The app logs KWin script-loading failures rather than silently claiming tracking works.
- No tray icon: check Plasma's hidden system-tray entries.
- Find logs: `find ~/.var/app/io.github.Corbino50211.SnowDesktop -name '*.log'`.
- Uninstall: `flatpak uninstall --user io.github.Corbino50211.SnowDesktop`.

CI builds the application inside the Freedesktop SDK with locked, vendored Cargo dependencies and network-free build commands, runs the core and Linux tests, installs the Flatpak, and runs its `--version` smoke check. Actual KWin interaction, multi-monitor scaling and suspend/resume still require testing on a Plasma desktop.

## Build locally
Install Rust, Flatpak and flatpak-builder. From the repository root:

```sh
mkdir -p cargo-home
cargo vendor --locked --manifest-path native/linux/Cargo.toml --versioned-dirs vendor > cargo-home/config.toml
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
python3 flatpak/prepare-sources.py
flatpak-builder --user --install --force-clean --disable-rofiles-fuse --install-deps-from=flathub --repo=flatpak-repo flatpak-build flatpak/io.github.Corbino50211.SnowDesktop.yml
flatpak build-bundle --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo flatpak-repo Snow-Desktop-KDE-x86_64.flatpak io.github.Corbino50211.SnowDesktop
```
