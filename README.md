# berth

[![CI](https://github.com/andrewfader/berth/actions/workflows/ci.yml/badge.svg)](https://github.com/andrewfader/berth/actions/workflows/ci.yml)

A dock and an Alt+Tab window switcher for the COSMIC desktop. It is a normal
Wayland client: no compositor patch, no fork of COSMIC.

- **Dock**: one on every monitor, translucent, blurred by the compositor, icons
  swell under the pointer. It hides only when a window actually needs its space
  and returns when the pointer touches the bottom edge. What each click and
  scroll does is yours to decide, and a right-click opens a menu.
- **Overview**: tap the Super key or push the pointer into the top-left
  corner to spread out the windows of the workspace you are on, scroll to go
  round the other workspaces, type to search every window or find an app, then
  click or press Enter.
- **Switcher**: hold Alt and tap Tab for a row of live window thumbnails over a
  dimmed, blurred desktop. Release Alt to switch.

It works with no configuration: the dock starts with the apps pinned to the
COSMIC dock and the icon theme chosen in COSMIC Settings.

## Install

```sh
git clone https://github.com/andrewfader/berth
cargo install --path berth
```

It needs Rust nightly (rustup picks it up from `rust-toolchain.toml`) and the
`libxkbcommon` development files.

Start it by hand with `berth`, or at login as a user service:

```sh
mkdir -p ~/.config/systemd/user
cat > ~/.config/systemd/user/berth.service <<'UNIT'
[Unit]
Description=berth dock and window switcher
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=%h/.cargo/bin/berth
Restart=on-failure
KillMode=process

[Install]
WantedBy=graphical-session.target
UNIT
systemctl --user enable --now berth.service
```

`Restart=on-failure` brings berth back if it crashes or the compositor restarts.
Apps started from the dock live in scopes of their own, so they keep running
through such a restart; `KillMode=process` keeps it so for apps started without
a user manager. Plugging and unplugging monitors needs no restart: each monitor
gets a dock when it appears and loses it when it goes.

### Replace COSMIC's own dock and switcher

Turn the COSMIC dock off in Settings → Desktop → Dock.

Alt+Tab stays COSMIC's shortcut; only the command behind it changes. COSMIC reads
that command from a `system_actions` file, and a user copy replaces the system
one as a whole, so copy it and change two lines:

```sh
dir=~/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1
mkdir -p "$dir"
sed -e "s|cosmic-launcher alt-tab|$(command -v berth) switch next|" \
    -e "s|cosmic-launcher shift-alt-tab|$(command -v berth) switch previous|" \
    /usr/share/cosmic/com.system76.CosmicSettings.Shortcuts/v1/system_actions \
    > "$dir/system_actions"
```

Delete that file to get COSMIC's switcher back.

To open the overview with a tap on the Super key, add this line inside the
braces of `custom` in the same folder (create the file with `{` and `}` around
the line if it does not exist). Super held with another key stays a shortcut.

```
    (modifiers: [Super]): Spawn("/home/YOU/.cargo/bin/berth overview"),
```

COSMIC's launcher stays on Super+/.

## Configure

`~/.config/berth/config.toml`. Every key is optional; these are the defaults.

```toml
[dock]
edge = "bottom"           # "bottom", "top", "left" or "right"
icon-size = 48            # 16 to 256
magnification = 1.6       # 1.0 turns the swell off, up to 3.0
opacity = 0.55            # 0.0 clear to 1.0 solid
blur = true
autohide = "intelligent"  # "intelligent", "always" or "never"
windows = "all"           # "this-monitor": each dock shows only its monitor's windows
# pinned = ["firefox", "org.gnome.Nautilus"]   # see "Pinned apps" below

# [dock.monitor.DP-3]     # pins for one monitor only, by its output name
# pinned = ["mpv", "steam"]

[dock.actions]
click = "toggle"
shift-click = "launch"
ctrl-click = "close"
middle-click = "launch"
right-click = "menu"
scroll-up = "cycle-back"
scroll-down = "cycle"

[animation]
enabled = true            # false: everything moves in a single step
speed = 1.0               # 0.25 (slow) to 4.0 (fast)
launch = "cube"           # what a starting app's icon does: "cube" spins, "bounce" hops, "none"

[overview]
opacity = 0.6             # how dark the desktop gets behind the windows
blur = true
hot-corner = "top-left"   # "top-right", or "off"

[switcher]
opacity = 0.45            # how dark the desktop gets behind the row
blur = true
windows = "all"           # "this-workspace": leave out windows on other workspaces
```

| Action | On a running app | On an app with no windows |
| --- | --- | --- |
| `launch` | starts another instance | starts it |
| `focus` | raises its most recently used window | starts it |
| `toggle` | raises it, or minimizes it if it already has focus | starts it |
| `cycle`, `cycle-back` | steps through its windows | starts it |
| `minimize` | minimizes all its windows | nothing |
| `close` | closes its most recently used window | nothing |
| `quit` | closes all its windows | nothing |
| `menu` | opens the menu: its windows, New Window, Pin/Unpin, Quit | opens the menu: Open, Unpin |
| `none` | nothing | nothing |

A misspelled key, an unknown action or a value out of range stops startup with a
message naming it.

`berth reload` reads the file again without a restart. If the new file has a
mistake, berth says so and keeps running with the old settings.

### Pinned apps

Without `pinned` in the file, the dock starts from the COSMIC dock's favorites
and "Pin to Dock" / "Unpin from Dock" in the menu change it; the result is kept
in `~/.local/state/berth/pinned`. With `pinned` in the file, the file decides and
the menu does not offer pinning.

A monitor with its own `[dock.monitor.NAME]` pins always follows the file, and
its menu does not offer pinning. `cosmic-randr list` shows the output names.

In the menu, the arrow keys move, Enter chooses, and Escape or a click anywhere
else closes it.

### Shift-click and Ctrl-click

COSMIC tells a program about modifier keys only while it has the keyboard, so
berth borrows the keyboard for the length of a left click and hands it straight
back. To avoid even that, give `shift-click` and `ctrl-click` the same action as
`click`; berth then never asks for the keyboard.

`berth go 3` goes to the app at the third place on the dock: it raises it,
starts it if it is not running, or steps to its next window if it is already in
front. Bind it to keys of your choice in COSMIC's custom shortcuts.

`berth windows` lists the windows berth tracks with the app id it matched them
to, most recently used first. Those ids are what `pinned` takes.

The hot corner opens the overview when the pointer arrives in that corner of a
monitor and closes it when the pointer comes back. It fires once per visit: leave
the corner before poking it again. A corner that leads onto another monitor is
not hot, because the pointer slides past it instead of stopping there; with
monitors side by side, only the outer ones have a hot corner. It is above
fullscreen windows too.

The overview shows the windows of the workspace in view. Scrolling moves the
desktop to the next or previous workspace that has windows, wrapping round at
the ends, and the overview follows it. Typing searches the windows of every
workspace.

In the overview, Ctrl with a number goes straight to the window carrying that
number, the arrow keys and Tab move, Enter goes to the selected window
or starts the selected app, Backspace erases, and Escape, a second tap on Super
or a click on the backdrop closes it.

In the switcher, Tab and the arrow keys move, Shift+Tab moves back, Enter or
releasing the modifier switches, Escape or a click on the backdrop cancels, and
a click on a window switches to it.

## Security

- berth is controlled through a socket in `$XDG_RUNTIME_DIR` that only your user
  can open, and it checks that whoever connects is you. The only requests are
  switch, list windows and reload.
- Apps are started from their desktop entry without a shell, and berth never
  logs its environment.
- Each app starts in a systemd scope of its own,
  `app-berth-<app id>-<random>.scope` under `app.slice`, as
  [systemd's desktop conventions](https://systemd.io/DESKTOP_ENVIRONMENTS/)
  describe. The kernel records that scope on every process and socket the app
  makes, so `systemd-cgls`, `ss -e` and monitoring tools can tell apps apart
  from each other and from berth, and `systemctl --user` can limit or stop one
  app. Without a systemd user manager apps start as plain children of berth.
- Icon files larger than 8 MiB, and PNGs claiming more than 4096 pixels a side,
  are not decoded; the app gets a lettered tile instead.
- The release build aborts on a bug instead of limping on; the user service
  restarts it.

## Develop

```sh
bin/verify
```

runs the formatter check, clippy with warnings as errors, the unit specs and the
end-to-end scenarios. The scenarios boot a private, headless desktop (sway
hosting a nested `cosmic-comp`) and drive it with a virtual pointer and
keyboard, so they need `sway`, `cosmic-comp`, `cosmic-randr`, `grim` and
`dbus-run-session` installed. They never touch the session you are sitting in.

## Not done

- A dock with so many apps that it does not fit even at the smallest icon size
  (16, without the swell) runs off the ends of the monitor.
- `windows = "this-monitor"` is covered by unit specs only: the nested COSMIC used
  for the end-to-end scenarios has one output, and sway, used for the
  multi-monitor scenarios, does not say which monitor a window is on.
