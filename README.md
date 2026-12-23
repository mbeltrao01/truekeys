<p align="center">
  <img src="docs/img/truekeys-banner.svg" alt="truekeys" width="560">
</p>

<p align="center"><b>English</b> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/img/banner-dark.gif">
    <img alt="The keyboard and mouse layout changing with the player's state: on foot, aiming, weapon wheel, car, radio menu, aircraft, parachute, menus" src="docs/img/banner-light.gif" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://fivenine.github.io/truekeys/"><img src="docs/img/open-map.svg" alt="Open the interactive control map" height="56"></a>
</p>

Native keyboard & mouse controls for one console build of a game that PC hosts can run.

> **This is a community fork** of [FiveNine/truekeys](https://github.com/FiveNine/truekeys), kept by
> [mbeltrao01](https://github.com/mbeltrao01). truekeys was made by **FiveNine** and its
> contributors; this fork brings together fixes that were waiting there. See
> [Credits](#credits) and [what's different](#whats-different-in-this-fork).

> **Still in progress.** Some adjustments are probably still needed: part of the changes have only been
> through automated tests, not the game. Everyone is free to contribute fixes, tests or translations.
> See [Contributing](#contributing).

## What's different in this fork

On top of truekeys 0.6.2. "Not tried in game" means only the automated tests cover it here.

### 0.10.6

- The mouse moves the view while a character is being studied (right mouse + C), as the right stick does.
  Confirmed in the game. With `camera = native` it now turns by the mouse's own movement, as when aiming,
  not at a stick's speed. Confirmed in the game.
- The mouse wheel zooms the phone's camera instead of switching weapons. It presses what it has in `[menu]`
  (the up / down arrows). Confirmed in the game.
- The light of the phone's camera is on the middle mouse button, not `Tab`, which drew a weapon there
  as well; a new `[phone_camera]` section has the keys. Confirmed in the game.
- The phone camera's prompts show those keys: the middle button for the light, the wheel for the zoom.
  Confirmed in the game.

### 0.10.5

- [mbeltrao01's keys](#mbeltrao01s-keys): on foot R sends the strikes as it did before 0.9, to break doors in
  during robberies. Tried in the game: it works.

### 0.10.4

- A new preset with the keys of the player who keeps this fork: [mbeltrao01's keys](#mbeltrao01s-keys).

### 0.10.3

Not tried in the game yet.

- Flying the drone down no longer leaves it: `F` does that now, and what else `Ctrl` does natively is
  let go while the drone is flown.
- The mouse turns the drone about three times as fast for the same movement, up to the drone's own
  top speed. `drone_sensitivity` in `[mouse]` sets it, also from the app.
- The "everything near WASD" preset drops the weapon with X in the weapon wheel (Tab + X), instead of
  Ctrl.

### 0.10.2

From a play session's log. Tried in the game since: the drone's keys and the wheel in the menus.

- Photo mode opened from a car has the keys it has on foot: W / S move the camera forward / back too.
- The mission drone flies like the fly: the mouse turns it (smoothly), W / S and A / D move it, Space
  and Ctrl are its height. A new `[drone]` section has the keys.
- The wheel and the mouse buttons work on the pause menu's other tabs: the map kept them after
  switching tabs.
- Holding the character menu's key in a vehicle, Q confirms the character without opening the radio
  (`[switch]`).
- The "everything near WASD" preset: L Alt held opens the character menu and Q confirms (both on one
  key never confirmed); L Ctrl crouches on a tap and rests when held (the first tap of the double
  press crouched before the rest); V changes the camera as soon as it is pressed; X only holsters
  (the game never reads its drop action: drop in the weapon wheel, Tab + Ctrl).

### 0.10.1

Not tried in the game yet.

- Button prompts say how to press the key: a function you have on a hold shows its keycap with an
  arrow pressing down on a line, one on a double press with `2x`. In menus and for a tap the keycap
  stays plain.
- A prompt for an action with a key of its own and another one while aiming shows the one that
  always works (Reload on `T`, and on `R` only while aiming, showed `R`).
- Prompts follow keys changed while the game runs; they could keep showing the old key until the
  next start.

### 0.10.0

The app, made over so that nobody needs to know `truekeys.ini` to use it. The controls themselves
are the ones of 0.9.1.

- **Home** says where things stand: three steps to set up, then what to do next.
- **Controls** (was Bindings): a key's functions in four cards, on press, tap, hold and double tap;
  each can be moved, taken off or given another way of pressing. "Add" asks how the key is pressed,
  then what it does, says which key does it now and moves it from there. A **List** view shows every
  function and its key, and the usual ones without a key. What the game keeps on a button for
  minigames and missions is folded away as "extra functions".
- **Problems** appear once each, in plain words, with the button that fixes them.
- **Presets** has its own tab, with what each ready-made one changes, key by key. Switching asks
  first when your keys aren't saved as a preset, and no longer resets your mouse speeds, timings,
  the log or the VODKA switch.
- **Settings**: every mouse, timing, flight, menu and map option as a slider, switch or key.
- **Help**: how it works, a tester that says whether a press counts as a tap, a hold or a double
  tap, and what to check when something is wrong.
- All of it in Portuguese too, the names of the game's actions included. The names `truekeys.ini`
  uses show with **Advanced mode** (Settings).
- A function on a tap, hold or double tap no longer counts as missing, and Reload with a melee move on
  another key no longer counts as a conflict.

### 0.9.1

- The fly's keys no longer come on for a moment after a menu closes, when the game reads every
  action once (seen in a player's log).

### 0.9.0

None of it has been tried in the game yet.

| Change | Issues |
|---|---|
| Preset "Close to WASD (RDR2 / GTA 5)": what the arrow keys and the numpad do in play moves within reach, several functions to a key by tap, hold or double press | this fork |
| `double:` targets: on while the second press of a double press is held (`double_ms`) | this fork |
| Eight more spare keys, F25 to F32, for functions that share a key by the length of the press | this fork |
| "Advanced Skunk Apeonomics": the mouse turns the fly, W / S are its speed, A / D go sideways, Space / Ctrl are its height (the `[fly]` section; I J K L before) | [137](https://github.com/FiveNine/truekeys/issues/137), [172](https://github.com/FiveNine/truekeys/issues/172), [178](https://github.com/FiveNine/truekeys/issues/178) |
| Letting go of Alt no longer opens the window's system menu when Alt has a function in play | this fork |

### 0.8.0

Worked out from the open issues upstream. None of it has been tried in the game here; where it says
"players", they reported that the same edit to their own file worked.

| Change | Issues |
|---|---|
| The mouse is also the right stick where no camera takes it: shops, hairdresser, wardrobe, car shop, inspecting objects and people, scripted cameras, minigames (`right_stick`) | [116](https://github.com/FiveNine/truekeys/issues/116), [128](https://github.com/FiveNine/truekeys/issues/128), [177](https://github.com/FiveNine/truekeys/issues/177), [194](https://github.com/FiveNine/truekeys/issues/194), [245](https://github.com/FiveNine/truekeys/issues/245), [253](https://github.com/FiveNine/truekeys/issues/253) |
| `right_stick_key` (U) switches the mouse to the right stick by hand: the pressure washer (players: `camera = look`) | [97](https://github.com/FiveNine/truekeys/issues/97), [154](https://github.com/FiveNine/truekeys/issues/154), [207](https://github.com/FiveNine/truekeys/issues/207) |
| E searches a body before it takes the weapon beside it (players) | [105](https://github.com/FiveNine/truekeys/issues/105), [149](https://github.com/FiveNine/truekeys/issues/149), [186](https://github.com/FiveNine/truekeys/issues/186), [198](https://github.com/FiveNine/truekeys/issues/198), [248](https://github.com/FiveNine/truekeys/issues/248) |
| In vehicles, locking on to a person is on Y, so E orders at a drive-through (players) and starts a challenge | [166](https://github.com/FiveNine/truekeys/issues/166), [209](https://github.com/FiveNine/truekeys/issues/209) |
| Letting go of a grab is off R (players), which broke takedowns; W A S D move in a grapple | [215](https://github.com/FiveNine/truekeys/issues/215) |
| I J K L fly in "Advanced Skunk Apeonomics" (players) | [137](https://github.com/FiveNine/truekeys/issues/137), [172](https://github.com/FiveNine/truekeys/issues/172), [178](https://github.com/FiveNine/truekeys/issues/178) |
| Tagging a target is on T instead of the right arrow | [92](https://github.com/FiveNine/truekeys/issues/92) |
| The wheel scrolls a menu's long pages (`menu_scroll`) | [93](https://github.com/FiveNine/truekeys/issues/93), [211](https://github.com/FiveNine/truekeys/issues/211) |
| `heli_steer`: a helicopter on the mouse; a preset for keyboards without a numpad | [151](https://github.com/FiveNine/truekeys/issues/151), [173](https://github.com/FiveNine/truekeys/issues/173), [174](https://github.com/FiveNine/truekeys/issues/174), [233](https://github.com/FiveNine/truekeys/issues/233) |
| `repeat(on-off):` taps an action while its key is held; the "Hold Shift to sprint" preset uses it | [168](https://github.com/FiveNine/truekeys/issues/168) |
| Victory: its own keyboard mode goes off in every installed version, with `vodka = on` | [148](https://github.com/FiveNine/truekeys/issues/148), [190](https://github.com/FiveNine/truekeys/issues/190) |
| A cover prompt in a vehicle shows the key that answers it | [59](https://github.com/FiveNine/truekeys/issues/59), [64](https://github.com/FiveNine/truekeys/issues/64) |
| Dragging the map over a remote desktop | [171](https://github.com/FiveNine/truekeys/issues/171) (part) |
| Updating: an action whose new key is one you changed stays on its old key, instead of on none | this fork |
| "Access is denied" on installing says what to try | [251](https://github.com/FiveNine/truekeys/issues/251) |

### 0.7.0

| Change | From |
|---|---|
| Arcade games on the mouse; the wheel scrolls phone pages | mbeltrao01 ([#153](https://github.com/FiveNine/truekeys/pull/153)) |
| Throwing or dropping an item no longer kicks the bin | BJ-Hawk ([#214](https://github.com/FiveNine/truekeys/pull/214)) |
| Knives and melee weapons: click swings, aim + click throws the knife | bencrow7-cpu ([#204](https://github.com/FiveNine/truekeys/pull/204)) |
| Cartel Heist's cable follows the mouse | voznyiarsen ([#182](https://github.com/FiveNine/truekeys/pull/182)), detection narrowed here |
| The mission drone turns with the mouse | voznyiarsen ([#218](https://github.com/FiveNine/truekeys/pull/218)), helicopters keep mouse look; not tried in game |
| Company Cars: G confirms | kamotora ([#231](https://github.com/FiveNine/truekeys/pull/231)) |
| The map keeps a picked place's card open | ncla ([#196](https://github.com/FiveNine/truekeys/pull/196)) |
| Chapter 5's grate cutter | cxy0072019-sketch ([#143](https://github.com/FiveNine/truekeys/pull/143)) |
| `overlay_key` frees the mouse for another mod's window | Vausito ([#240](https://github.com/FiveNine/truekeys/pull/240)) |
| Planes: A / D roll, `plane_steer` puts the stick on the mouse | DaSonOfPoseidon ([#169](https://github.com/FiveNine/truekeys/pull/169)) |
| Keypad direction keys can be set | m0rphMZ ([#175](https://github.com/FiveNine/truekeys/pull/175)) |
| PengVIn: newer settings, Wayland keyboard and pointer | lucius-core ([#235](https://github.com/FiveNine/truekeys/pull/235)), gw1337x ([#202](https://github.com/FiveNine/truekeys/pull/202)) |
| VODKA: also switches off `NativeActions`, `KeyboardDriving`, `WheelWeaponSwitch` and `AutoPadLayout` when they are on (dead E and clicks); not tried in game | this fork |
| Proton: no crash when a controller takes over ([#150](https://github.com/FiveNine/truekeys/issues/150)); not tried in game | this fork |
| The app in Portuguese (Brazil), by the system's language or in Settings | hugocosta7400-ops ([#234](https://github.com/FiveNine/truekeys/pull/234)), finished here |
| The zip works with Americas Launcher's install button again ([#197](https://github.com/FiveNine/truekeys/issues/197)); not tried with the launcher | this fork |

## Install

1. Download from [Releases](https://github.com/mbeltrao01/truekeys/releases):
   - **Windows:** `truekeys-<version>-windows.zip`. **Extract all of it** to a folder (right-click →
     *Extract All…*): `truekeys.exe` needs `truekeys.dll` next to it, and running it from inside the
     zip doesn't bring that along.
   - **Linux:** `truekeys` (one file; make it executable first: right-click → Properties →
     *Allow executing*, or `chmod +x truekeys`).
2. Run `truekeys`. On the **Home** tab press **Browse…** and pick the game folder (the one with the
   game's `.exe`). It checks that the game is the [supported build](#supported-build).
3. Press **Install**.
4. Start the game with your host the way you always do. truekeys is on for the whole session; to play
   without it, uninstall it (or start the game without it).

To update, run a newer `truekeys` and press **Update**: your `truekeys.ini` gets the new default
bindings and keeps every line you changed, added or removed (the old file stays as
`truekeys.ini.before-<n>`). **Uninstall** puts the game's files back as they were and removes
every file truekeys made: the icon library, `truekeys.ini` and its backups, and the logs. Copy
`truekeys.ini` somewhere else first if you want to keep your bindings.

What it does in the game folder:

- `amd_fidelityfx_loader_xbox.dll`: the game's FidelityFX loader is kept as
  `amd_fidelityfx_loader_xbox_original.dll` and truekeys takes its place. Hosts load the DLLs a
  game ships beside its exe, so truekeys starts with the game; every call to the loader goes on to
  the original, so the game's upscaler works as before.
- `input_icons_truekeys.gfx`: the keycap icons for button prompts.
- `truekeys.ini`: your bindings (new, or upgraded as above).

Without a window: `truekeys --install <game folder>` (also `--uninstall`, `--status`).

### Changing your keys

The **Controls** tab of the same app edits `truekeys.ini` for you. Pick a situation on the left
(on foot, a vehicle, the menus); each key on the keyboard and mouse shows what it does there. Click
a key to see all of it in the panel below: **Add** gives it a function on press, tap, hold or double
tap, **Move** takes one to another key, and dragging one key onto another swaps them. **Save** writes the file (it backs up the old one first). While the
game runs, saved changes go live within a second; changes to `[native]` keys wait until the game
has closed and are written then, since changing those mid-game can crash it.

**Presets** are sets of bindings to switch between: the **Presets** tab, or a
global hotkey such as `Alt+F2`, also while you play. Switching puts that preset in the game's
`truekeys.ini`; Save also updates the preset in use. The **Settings** tab
has backups, mouse and timing options, and the switch for the run log. The app keeps its own
files (settings, presets, backups) in a `truekeys-data` folder beside the program and nowhere else:
move or copy the two together. On Linux, the global hotkeys need X11 or XWayland (games under Wine
use XWayland).

### mbeltrao01's keys

The keys of the player who keeps this fork, ready to use. In the app: **Presets** →
**mbeltrao01's keys** → **Use**. Your mouse speeds, timings and VODKA switch stay as you have them, and
you can go back to any other preset. The file is also [on its own](https://github.com/mbeltrao01/truekeys/releases/latest/download/mbeltrao01.truekeys.ini), to bring in with **Import…**
or to edit.

| Key | What it does |
|---|---|
| `R` | Strike, on foot and in a vehicle |
| `T` | Reload |
| `L Ctrl` | Tap: crouch. Hold: rest |
| `L Alt` | Hold: character menu, `Q` confirms |
| `X` | Holster; in the weapon wheel (`Tab` held), drop the weapon |
| `B` | Ping. Hold: the second option |
| `V` | Camera. Aiming: aim down the sight, held the scope / weapon special |
| `Mouse 3 / 4 / 5` | Phone / pause / map |
| `Wheel` | On foot: weapons. In a vehicle: radio station |
| `E` | Interact. In a vehicle, held: talk, left / right click reply |
| `H` | In a vehicle, held: the roof |
| `1 / 3` | In a vehicle: indicators |
| `L Shift / L Ctrl` | Motorbike and bicycle: lean |
| `Mouse` | Flies planes and helicopters; hold `L Ctrl` to look around |

It needs a mouse with two side buttons. The pressure meter has no key here: for gym reps, the safe drill
or slow driving, give it one in **Settings**.

### PengVIn

[PengVIn](https://github.com/lobomfz/PengVIn) runs the game on Linux without Wine. The Linux
installer sets truekeys up for it when you tick **I use PengVIn** (without a window:
`--install <game folder> --pengvin`). It is off unless you pick it, and an update keeps your choice;
untick it (`--no-pengvin`) to take it out again. That adds two things, and **Uninstall** takes both
back:

- `vcruntime140_1.dll` in the game folder: a second copy of truekeys, with the game's own file kept
  as `vcruntime140_1_original.dll`. PengVIn serves the FidelityFX loader itself while its FSR 4 is
  on and never loads the file; this one it always loads. On other hosts it only passes calls on.
- `keyboard_mouse = false`, `keyboard_to_title = true` and `mouse_capture = true` under `[input]` in
  `~/.config/PengVIn/config.toml`. PengVIn's own keyboard and mouse mode changes the same places in
  the game's code, so only one of the two can be on. If it is on, truekeys stays off and says so in
  `truekeys.log` (written in that case even with logging off). With another settings file
  (`--config`) or a profile that switches it on, set these lines there yourself.

PengVIn sends no window messages, so truekeys reads the mouse from the display server (Wayland, or
X11). PengVIn keeps the pointer hidden and locked to the window, so menus and the map show no
arrow: the item under truekeys' own pointer lights up as you move. PengVIn's keys for letting go of
the mouse, F2 and the key left of 1, still work.

### VODKA

[VODKA](https://github.com/skuza-oss/vodka) has a keyboard and mouse mode of its own (a pretend
controller from your keys, mouse look, its own key prompts). It changes the same places in the game
as truekeys, so the two fight. Tick **I use VODKA** in the installer (without a window:
`--install <game folder> --vodka`) to switch VODKA's mode off. It is off unless you pick it, and
an update keeps your choice; untick it (`--no-vodka`) to take it out again. That does two things,
and **Uninstall** takes both back:

- `Enabled = 0` in `bindings.ini` in the game folder, which is where VODKA keeps its bindings, and
  `NativeActions`, `KeyboardDriving`, `WheelWeaponSwitch` and `AutoPadLayout` to 0 where they are on.
  Only those lines change, each with a comment holding the line that was there.
- `vodka = on` in `truekeys.ini`. With it, truekeys checks the bindings file VODKA really uses each
  time the game starts (VODKA's launcher passes it to the game). If you picked another bindings file
  in VODKA's launcher, or switched VODKA's mode back on in its menu, truekeys switches it off there
  and shows a note in the game asking you to restart once.

Your keys stay in `truekeys.ini`. Don't point VODKA's bindings file setting at `truekeys.ini`: the
two files look alike but mean different things, and VODKA stops with an error such as
`bindings.ini line 95: invalid key: Unsupported key binding: PING`.

Without the option, `truekeys-run<N>.log` says when VODKA's mode is on.

### Antivirus warnings

The installer isn't code-signed yet, and a plug-in that stands in for a game DLL, patches the game's
code and reads the keyboard looks a lot like malware to automatic scanners, so a few engines may
flag it (generic names such as `W32.Malware.…` or `Wacatac…!ml`). On Windows the plug-in ships as
its own file (`truekeys.dll`, the one the installer puts in the game folder) rather than hidden
inside the installer, so each can be checked on its own. Each release lists every file's SHA-256 so
you can check yours on [VirusTotal](https://www.virustotal.com). Everything is built from the source
in this repository ([Build](#build)); you can build it yourself.

Some scan bots also run public YARA rules. Rules that match truekeys and why: `ProgramLanguage_Rust`
and `TTP_lang_rust` (it's written in Rust), `DontDoThatNoReally` (credit-card-number patterns that
match the digit table every Rust program uses to print numbers), `WaterBug_ComRat` (a count of one
common x64 instruction pattern, met by the installer's GUI library).

## What it is

Each key sends the game's **own control actions** for the player's current state (on foot, in
each kind of vehicle, in menus) instead of pretending to be a controller. The mouse turns the
camera inside the game's own camera update and works the menus, the map, the weapon wheel and the
lockpick minigames, and button prompts show keycaps instead of controller buttons.

Nothing from the game is included, and the game's exe isn't changed: the installer puts truekeys
next to **your own copy** of the game (`game.exe`, the supported build below), and your host runs
the game as it always has.

## Supported build

| File | SHA-256 |
|---|---|
| `game.exe` | `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993` |

The runtime uses fixed code addresses of this build. The installer refuses any other.

## What you need

- Your own copy of the supported `game.exe`.
- A host that runs it on PC, loads the DLLs the game ships beside its exe (larp, larp-amd and
  whiplash do) and delivers raw mouse input (`WM_INPUT`) to the game's window; or
  [PengVIn](#pengvin).

Nothing about the host needs changing. truekeys ignores the controller input the host makes from
your keyboard and mouse, so keys only do what `truekeys.ini` says. A controller still works: use
it and it has the game until you touch the keyboard or mouse again (`host_pad = auto` in
`truekeys.ini`, see [Using it](#using-it)).

## Build

Requirements: [rustup](https://rustup.rs) (the toolchain and Windows target in
`rust-toolchain.toml` install themselves), Python 3 with Pillow, and for the Windows installer
from Linux [cargo-xwin](https://github.com/rust-cross/cargo-xwin).

```sh
cargo build --release -p truekeys-runtime --features standin --target-dir target/standin   # the DLL the installer puts in
cargo build --release -p truekeys-runtime --features pengvin --target-dir target/pengvin   # the one for PengVIn (Linux installer)
python3 tools/build_icon_library.py                                                        # out/input_icons_truekeys.gfx
cd installer
cargo build --release --target x86_64-unknown-linux-gnu                                    # the Linux installer
cargo xwin build --release --target x86_64-pc-windows-msvc                                 # the Windows installer
cd ..
python3 tools/package_release.py                                                           # out/release: the Windows zip, the Linux installer, SHA-256s
```

The installers carry the icon library and the ini, and the Linux one the DLL too (the Windows one
reads `truekeys.dll` from beside itself and checks its SHA-256), so build those first. Tests:
`cargo test --target x86_64-unknown-linux-gnu -p truekeys-host -p truekeys-controls -p truekeys-runtime`, in
`installer/` `cargo test --target x86_64-unknown-linux-gnu`, and
`python3 -m unittest discover -s patcher` (use your host triple). After a change to
`config/truekeys.ini` is committed, run `tools/previous_defaults.py` so updates recognise the old default.

<details>
<summary><b>The older way: a patched copy of the exe</b></summary>

&nbsp;

`patcher/truekeys_patch.py /path/to/game.exe` (after `cargo build --release`) links the runtime
into a copy, `game_truekeys.exe`, next to the original, with the icon library and `truekeys.ini`.
The copy's hash differs from the original's, so hosts that know builds by hash need to be told
it's a patched copy (for larp-amd: `patches/`). The installer needs none of that; it also removes
these copies on Uninstall.

</details>

## Using it

- **Bindings:** `truekeys.ini` next to the game. Saved changes apply within a second while the
  game runs, except `[native]` lines: change those with the game closed. The file documents its own
  format: besides plain actions a key can carry `tap:` / `tap(from-to):` (timed taps), `toggle:`
  (on until pressed again), `key:` (acts as another key), `layer:` (a section in front while it is
  held or toggled), `short:` / `hold:` / `double:` (a tap, a longer press, a double
  press), `repeat(on-off):` (pressed and let go over and over while held), `level:` (steps the trigger pressure) and `weapon:` (weapon slots).
- **Logs** next to the game, only with `log = on` in `[options]` (off by default; the app's
  Settings tab has the switch): `truekeys.log` (start-up, icon library, prompt keycaps, one file
  replaced each run), `truekeys-run<N>.log` (bindings read, states, key presses; the newest 10 are
  kept) and `truekeys-bindings-dump.tsv` (the game's own binding table). With logging off,
  `truekeys.log` only appears when truekeys can't start at all, saying why.
  `truekeys-status.txt` is always there: one small file saying whether truekeys read
  `truekeys.ini` with problems, replaced each time (the app checks it after a save).
- **Controller** (`host_pad = auto`, the default): press a button on a controller, or push a
  trigger or stick far, and the controller has the game: its buttons do what they do without
  truekeys, the camera behaves as the game has it, and new prompts show its buttons (a PlayStation
  controller's, when Windows shows one connected: with an Xbox pad plugged in as well, or the
  controller hidden behind a remapper, the pictures can be the other kind's). Any key, mouse
  button or wheel notch, or moving the mouse, gives the game back to the keyboard and mouse. The
  press that changes the device may not count yet, and it is one device at a time: a key and a
  controller button don't work together. Nothing is unhooked for this: the native keys' binding
  lists get their controller sources back in place, and the keys again afterwards.
  `host_pad = ignore` never lets a controller through; `keep` always lets the host's pad through
  (for hosts with a native keyboard mode), but leaves the native keys' actions off its buttons.
- **Mouse** (`[mouse]`): `camera = native` (the default) puts the mouse straight into the cameras'
  own look input, 1:1 with no stick and no lag; `direct`, `look` and `off` are the other ways.
  `sensitivity`, with `aim_sensitivity` (right mouse held) and `vehicle_sensitivity` on top,
  `vertical_sensitivity` and `invert_y`; scopes turn slower by their field of view (`zoom_scale`).
  In vehicles the camera stays where the mouse leaves it (`vehicle_auto_center = off`); `on` is the
  game's own swing back behind the vehicle, `auto` swings back 1.5 s after the mouse last moved.
  While the weapon wheel is held (Tab) the mouse points at a slot (`wheel_sensitivity`).
  The mouse is also the game's right stick for what isn't a camera of the player's (`right_stick`,
  `right_stick_sensitivity`): previews in shops, things being inspected, minigames. Where that
  doesn't start by itself, such as at the pressure washer, press `right_stick_key` (U); a second
  press gives the mouse back to the camera.
- **Weapon slots:** 1-6 pick a weapon class (1 unarmed, 2 melee, 3 sidearms, 4 binoculars /
  flashlight / fishing rod, 5 long guns, 6 other firearms / throwables); pressing it again goes to
  that class's next item. The wheel goes through the weapons, gadgets left out; through a scope or
  binoculars it zooms instead.
- **Trigger pressure:** some things read how far a controller's trigger is pulled (gym reps, the
  safe drill, revving). **Tap Alt** to open the pressure meter, move the mouse up / down to set
  0-100%, and tap Alt again to close it; or hold Alt to adjust only while held. The level stays
  where you leave it. For gym reps: hold both mouse buttons to lift, tap Alt, move the mouse slowly
  down to lower the weight, then back up for the next rep without letting go of the buttons. At the
  safe drill, which wants a different pressure on each trigger, the meter opens by itself and splits in two:
  hold both mouse buttons, move the mouse up / down for the left gauge and sideways for the right
  one, as the pictures in the gauges show.
  (Anywhere else, moving the mouse sideways with both buttons held splits it too.) The key,
  the mouse travel and the affected actions are `pressure_key`, `pressure_counts` and
  `pressure_actions`; `pressure_note = off` hides the reminder shown on loading in.
- **Vehicles:** W accelerates at the trigger pressure, 100% unless changed: if a car crawls or
  won't move, raise the meter. For a rev prompt, set the level the engine should hold, then hold W. Q
  opens and closes the vehicle / radio menu, which the mouse works. Motorbike and bicycle lean still
  use the pad's left stick (`Num8` / `Num5`): the game leans only from the stick, a known gap.
- **Aircraft:** W / S are the throttle. A helicopter yaws on A / D; a plane rolls on A / D, with the
  rudder on `Num4` / `Num6`. With `[mouse] plane_steer = on` the mouse is a plane's stick (up / down
  pitch, sideways the rudder, `plane_sensitivity`; the arcade crosshair's position shape) and the
  camera stays behind it; hold `plane_look_key` (the middle button) to look around. `heli_steer = on`
  does the same for a helicopter, sideways being the roll. Without a numpad, the app's "Keyboard
  without a numpad" preset puts all of it on I J K L, and "Close to WASD" flies both on the mouse.
- **As the fly** ("Advanced Skunk Apeonomics"): the mouse turns it, W / S are its speed forward and
  back, A / D go sideways, Space / Ctrl are its height (`[fly]`). If the mouse doesn't turn it, press
  `right_stick_key` (U).
- **Minigames:** while a lockpick minigame is open (slim jim, hotwire) the mouse is the right
  stick and W A S D the left one; a `[minigame]` section goes in front for other keys. The snap gun
  has one stick, on the mouse: move it to find the direction the lock wants, left click pulls the
  trigger. Guiding the camera cable at the safe: W / S push and pull, the mouse sideways bends it
  (`wheel_sensitivity`). In the JoySystem arcade games: Bang for Buck (hunter), the mouse moves
  the crosshair (left click shoots, right click reloads, Q / Tab change weapon); with
  `arcade_aim_mode = position` (the default) the crosshair goes as far as the mouse went, catching
  up in about `arcade_aim_smoothing` ms. Street Trash 3 (survivor), Time Jackers (twinshooter) and
  Tenebrae Lux are twin-stick shooters: the mouse points the right stick, which stays where it was
  left, and holding `arcade_fire_key` (left click) shoots (Street Trash 3: Shift sprints, C uses
  the medkit, Space picks up). `arcade_aim_sensitivity` tunes the aim if it doesn't feel right
  (`vertical_sensitivity` scales its vertical axis).
- **The phone:** browsed, the clicks and the wheel are the phone's (`[menu]`), whatever
  `phone_navigation_sensitivity` is; on a page that scrolls the wheel scrolls it
  (`phone_scroll_strength`), elsewhere it steps up and down.
- **Menus with the mouse:** the item under the mouse gets the focus, a click picks it (only over
  an item), and the wheel moves up and down. On the map, a click sets a waypoint, a drag moves the
  map, the middle button adds a marker and the side buttons switch tabs. The cursor stays in the
  game's window while the game is in front; Alt+Tab lets it go (`confine_cursor`).
- **Another mod's window over the game** (an editor, a mod menu): set `overlay_key` in `[options]`
  (no key by default) and press it. The mouse cursor comes out and moves freely, and no key or
  click reaches the game until you press it again.
- **Settings with the mouse:** click `<` or `>` on a row to change its value (hold to repeat),
  drag along a 1-10 bar to set it, and drag the scrollbar right of the list to scroll. These send
  the native Left / Right keys, so they work wherever the arrow keys do.
- **F11 / F8** (for finding things out): F11 writes `truekeys-dump-<n>.txt` (the game's controls by
  input context, the camera, the inventory), the menus' focus trees (`truekeys-menu-tree-<n>.txt`)
  and an `INPUT_` name scan (`truekeys-names-<n>.txt`); F8 starts and stops an input recording,
  `truekeys-timeline-<n>.txt`. Notes behind these: [docs/research](docs/research/native-input-notes.md).
- **Fishing:** Scroll down (toward you) to reel in and up to pay out. Each notch turns the
  reel input by 30° while luring and 90° after a successful hook. Left Alt can temporarily
  select the faster rate. Both reel prompts show the scroll-wheel icon. While a fish is on the
  line, A / D steer it (the "Control" prompt).

### Default controls

Every layout is also on the [interactive control map](https://fivenine.github.io/truekeys/). Click a state to open its layout:

<details>
<summary><b>On foot</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/foot-dark.png">
  <img alt="On foot: keyboard and mouse bindings" src="docs/img/foot-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Aiming (right mouse held)</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/aim-dark.png">
  <img alt="Aiming (right mouse held): keyboard and mouse bindings" src="docs/img/aim-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Weapon wheel (Tab held)</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/wheel-dark.png">
  <img alt="Weapon wheel (Tab held): keyboard and mouse bindings" src="docs/img/wheel-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Car & motorbike</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/car-dark.png">
  <img alt="Car & motorbike: keyboard and mouse bindings" src="docs/img/car-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Radio menu</b> (Q in a car)</summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/radio-dark.png">
  <img alt="Radio menu (Q in a car): keyboard and mouse bindings" src="docs/img/radio-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Bicycle</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bicycle-dark.png">
  <img alt="Bicycle: keyboard and mouse bindings" src="docs/img/bicycle-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Boat</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/boat-dark.png">
  <img alt="Boat: keyboard and mouse bindings" src="docs/img/boat-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Helicopter & plane</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/air-dark.png">
  <img alt="Helicopter & plane: keyboard and mouse bindings" src="docs/img/air-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Parachute</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/parachute-dark.png">
  <img alt="Parachute: keyboard and mouse bindings" src="docs/img/parachute-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Lockpicking minigames</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/lockpick-dark.png">
  <img alt="Lockpicking minigames: keyboard and mouse bindings" src="docs/img/lockpick-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Menus & map</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/menu-dark.png">
  <img alt="Menus & map: keyboard and mouse bindings" src="docs/img/menu-light.png" width="100%">
</picture>
</p>
</details>

## Troubleshooting

Click a problem to open it. When asking for help, switch the log on first (Settings tab, or
`log = on` in `truekeys.ini`), play until it happens, then include `truekeys.log`, the newest
`truekeys-run<N>.log` and your host's log from the start of the run.

<details>
<summary><b>Installed, but nothing changes in the game (no <code>truekeys-status.txt</code> next to it)</b></summary>

&nbsp;

**Cause.** truekeys isn't in place, or the game was started from another folder.

**Fix.** Run the installer on the folder the host starts the game from and check it says
*installed and up to date*. Verifying or updating the game's files puts the game's own
`amd_fidelityfx_loader_xbox.dll` back; install again afterwards.

</details>

<details>
<summary><b>I used the older patched exe (<code>game_truekeys.exe</code>) before</b></summary>

&nbsp;

Start the game's own exe again, and take out what the older way needed: `LARP_RETAIL_EXE`,
`LARP_CONTROLS=native` and the larp-amd patch aren't needed any more (keep `LARP_CONTROLS` on
anything but `pad`). The installer's **Uninstall** removes the old copy; if it finds one, truekeys
stays off inside it so the two never run at once.

</details>

<details>
<summary><b>Keys do two things at once (a key also presses a controller button)</b></summary>

&nbsp;

**Cause.** `host_pad = keep` in `truekeys.ini`, so the host's own keyboard-to-controller mapping
counts too.

**Fix.** Set `host_pad = auto` (the default): the host's pad input is dropped while you use the
keyboard and mouse, and a controller still works when you pick it up. `host_pad = ignore` drops it
always.

</details>

<details>
<summary><b>The controller does nothing, or only its sticks work</b></summary>

&nbsp;

**Cause.** `host_pad = ignore` or `keep` in `truekeys.ini` (an ini from before `auto`): `ignore`
drops the controller, and with `keep` the native keys still have its buttons' actions. Or the
input update hook isn't in (`truekeys-run<N>.log` then has a `DEVICE host_pad = auto needs ...`
line).

**Fix.** Set `host_pad = auto`. The log says `DEVICE controller in use` when a controller takes
over and `DEVICE keyboard and mouse in use` when the keys do.

</details>

<details>
<summary><b>The mouse doesn't turn the camera</b></summary>

&nbsp;

**Cause.** truekeys reads raw mouse input (`WM_INPUT`) from the game's window, and the host isn't
delivering it. `truekeys-run<N>.log` then says *no WM_INPUT has reached the mod's window hook*.

**Fix.** Use the host's keyboard & mouse mode (larp-amd: the default, or `LARP_CONTROLS=mnk`; not
`pad`), and click into the game window once so it captures the mouse.

</details>

<details>
<summary><b>PengVIn: nothing changes in the game, or the mouse does nothing</b></summary>

&nbsp;

**Cause.** Either truekeys isn't set up for PengVIn, PengVIn's own keyboard mode is still on, or
truekeys found no display connection to read the mouse from.

**Fix.** Run the installer with **I use PengVIn** ticked. If `truekeys.log` says *PengVIn's
own keyboard and mouse mode is on*, see [PengVIn](#pengvin) for the two settings. In
`truekeys-run<N>.log`, *MOUSE listening: …* says where the mouse comes from; *not listening* says
why it doesn't.

</details>

<details>
<summary><b>The car camera swings back behind the car, or the mouse turns too fast or slow</b></summary>

&nbsp;

**Cause.** `[mouse]` in `truekeys.ini`: `vehicle_auto_center = on` (the game's own swing back), or
the sensitivities.

**Fix.** `vehicle_auto_center = off` keeps the camera where the mouse leaves it (`auto`: until the
mouse has been still for 1.5 s). `sensitivity` sets the overall speed; `aim_sensitivity`,
`vehicle_sensitivity` and `vertical_sensitivity` multiply it. Saved changes apply at once.

</details>

<details>
<summary><b>Prompts show controller buttons, or two kinds of keycaps</b></summary>

&nbsp;

**Cause.** The host replaces the prompts itself, or truekeys didn't find its icon library.

**Fix.** Switch the host's own prompt replacement off (larp-amd: `LARP_PROMPTS=xbox`), and check
that `input_icons_truekeys.gfx` is next to the game's exe. `truekeys.log` says
*library: … loaded* when it found it.

</details>

<details>
<summary><b>The installer says "No supported game exe in this folder"</b></summary>

&nbsp;

**Cause.** The folder has no exe, or your `game.exe` is a different version.

**Fix.** Pick the folder with the game's `.exe`. Only the build with the SHA-256 under
[Supported build](#supported-build) works.

</details>

<details>
<summary><b>A new control from an update does nothing (e.g. Q for the radio menu)</b></summary>

&nbsp;

**Cause.** Your `truekeys.ini` is from before the update, and the update didn't upgrade it (older
patchers kept an existing file as it was).

**Fix.** Run the installer and press **Update** (or **Reinstall**): it upgrades your file and keeps
your own changes, and says which. Without the installer:

```sh
python3 patcher/ini_upgrade.py /path/to/game/truekeys.ini
```

It prints which of your changes it kept; `--dry-run` only shows that. The old file stays next to it
as `truekeys.ini.before-<n>`.

</details>

## How it works

- **App** (`installer/`, egui; `truekeys.exe` / `truekeys`). Home tab: finds the game exe by SHA-256, keeps the game's FidelityFX
  loader under another name and puts the runtime in its place (built with `--features standin`: a
  DLL whose entry starts truekeys and whose five exports jump to the original's), writes the icon
  library, writes or upgrades `truekeys.ini`. On Windows it reads the runtime from `truekeys.dll`
  beside itself (checked by SHA-256), hashes with the system's SHA-256 (CNG) and draws its window
  with the system's fonts, so it carries no other program, hash code or font data of its own; the
  Linux app is one file with everything inside. Controls tab (`installer/src/editor/`, the editor
  logic, and `installer/src/ui/`): keeps `truekeys.ini` as its lines, so edits change only the lines
  they touch and comments, order and line endings stay; shows what each key does per player state
  (sections, their parents and `[native]`); checks the file the way the runtime's parser does.
  Saving (`installer/src/app/engine.rs`) backs up, writes atomically, holds `[native]` changes back
  while the game runs and reads `truekeys-status.txt` to see the file taken, putting the old one
  back if truekeys reports problem lines.
- **Stand-in start-up** (`crates/runtime/src/standin.rs`): the host maps the game's DLLs and calls
  their entry before the game's own; truekeys' entry checks the image is the supported build
  (header time stamp and size) and starts the plug-in there, before any game code runs.
- **Runtime** (`crates/runtime`, a freestanding DLL): finds the Windows functions
  it needs through the game's import table and the loaded system modules, serves the icon
  library to every UI movie that asks for the game's own, swaps controller icons in prompts for
  the keycaps of the keys bound to them, and starts the controls.
- **Controls** (`crates/controls`): per frame (from the game's pad update) reads the keys, works out
  the player's state, and hands the bound actions' values to the game's action readers. Most
  keys are native bindings: the game's own keyboard device is attached to the player's controls
  and each action gets the key as its source, so the game itself decides what is active. The rest
  goes through the game's own functions, reached by redirected call sites (and one UI vtable slot)
  checked against the supported build: the cameras' look input (`camera.rs`), the menus' focus, Settings controls and hover
  (`menu.rs`), the world map's camera (`worldmap.rs`), weapon slots through the game's equip
  function (`weapons.rs`), the pressure meter as a small movie of our own on the game's UI (`ui.rs`,
  `meter.rs`), the note in the game's help text box (`toast.rs`), and the action readers and pad
  writers (`hooks.rs`).
- **Host layer** (`crates/host`): Windows plumbing without a C runtime: allocator, files, log,
  checked call-site redirects. On PengVIn (`native.rs`; told by the missing Windows module list) the
  functions come through the game's own `GetProcAddress`, the few it doesn't have are ours on the C
  library in the process, and the mouse is read on PengVIn's own Wayland connection with an event
  queue of ours, or from X11 raw events.
- **Icon library** (`tools/build_icon_library.py`): written from scratch (SWF / Scaleform GFx
  tags, AVM2 bytecode) with the pictures in `assets/`; only the class names the game looks icons
  up by come from the game.

## Layout

```
crates/host       Windows plumbing (no_std)
crates/controls   the controls
crates/runtime    the runtime (keycaps, start-up); with --features standin, the DLL the installer puts in
                  (--features pengvin: the one for PengVIn)
installer/        the app: installer and bindings editor (Windows and Linux)
patcher/          the older patcher, ini_upgrade.py (brings an old truekeys.ini up to date)
tools/            build_icon_library.py, previous_defaults.py (config/previous from git), package_release.py
assets/keycaps    keycap and stick pictures (glyphs.bin = keycap order)
assets/kenney     Kenney "Input Prompts" pictures used for controller buttons
config/           default truekeys.ini; previous/: every earlier default (for the upgrade); presets/: whole
                  layouts by players
docs/             the control map page (GitHub Pages) and the README images
docs/research     notes on the game's control system, Ghidra scripts
data/actions.tsv  the game's action table: index, name hash, name (where used)
patches/          larp-amd changes only the older patched exe needs
```

## Contributing

Some adjustments are probably still needed, and all help is welcome: fixes, tests in the game,
translations, documentation. Fork this repository, change what you like and open a
[pull request](https://github.com/mbeltrao01/truekeys/pulls), in English or Portuguese. Found
a problem? Tell us in the [issues](https://github.com/mbeltrao01/truekeys/issues). You are also
free to carry the project on in a fork of your own, under its license.

Read [CONTRIBUTING.md](CONTRIBUTING.md) first: native keyboard & mouse only (never controller
input), and one key per function. AI agents: [AGENTS.md](AGENTS.md).

## License

[GNU General Public License v3.0](LICENSE) for everything except the third-party content listed in
[THIRD-PARTY.md](THIRD-PARTY.md). You can use, change and share truekeys, but if you pass on a copy or
a changed version, it has to stay under the GPL, with its source available.

## Credits

**truekeys was created by [FiveNine](https://github.com/FiveNine)**, who
wrote most of what is here. This fork only continues that work; the original project is [FiveNine/truekeys](https://github.com/FiveNine/truekeys).

**Contributors to the original project**: [MaximusStalsky](https://github.com/MaximusStalsky), [Night6767](https://github.com/Night6767), [r32601366](https://github.com/r32601366), [Mikurosama](https://github.com/Mikurosama), [LightEastDS](https://github.com/LightEastDS), [nastyoof](https://github.com/nastyoof), [rafafunt](https://github.com/rafafunt), [theoutlawvv](https://github.com/theoutlawvv), [drdredd007](https://github.com/drdredd007), [cxy0072019-sketch](https://github.com/cxy0072019-sketch), [FIocker](https://github.com/FIocker) and
[everyone else there](https://github.com/FiveNine/truekeys/graphs/contributors).

**Pull requests brought into this fork**, by:

- [BJ-Hawk](https://github.com/BJ-Hawk): throwing or dropping an item no longer kicks the bin ([#214](https://github.com/FiveNine/truekeys/pull/214))
- [bencrow7-cpu](https://github.com/bencrow7-cpu): knives and melee weapons ([#204](https://github.com/FiveNine/truekeys/pull/204))
- [cxy0072019-sketch](https://github.com/cxy0072019-sketch): Chapter 5's grate cutter ([#143](https://github.com/FiveNine/truekeys/pull/143))
- [DaSonOfPoseidon](https://github.com/DaSonOfPoseidon): planes: rolling, and the stick on the mouse ([#169](https://github.com/FiveNine/truekeys/pull/169))
- [gw1337x](https://github.com/gw1337x): PengVIn: the Wayland keyboard and pointer ([#202](https://github.com/FiveNine/truekeys/pull/202))
- [hugocosta7400-ops](https://github.com/hugocosta7400-ops): the Portuguese translation this one started from ([#234](https://github.com/FiveNine/truekeys/pull/234))
- [kamotora](https://github.com/kamotora): Company Cars: G confirms ([#231](https://github.com/FiveNine/truekeys/pull/231))
- [lucius-core](https://github.com/lucius-core): PengVIn: its newer settings ([#235](https://github.com/FiveNine/truekeys/pull/235))
- [m0rphMZ](https://github.com/m0rphMZ): keypad direction keys ([#175](https://github.com/FiveNine/truekeys/pull/175))
- [ncla](https://github.com/ncla): the map keeps a picked place's card open ([#196](https://github.com/FiveNine/truekeys/pull/196))
- [Vausito](https://github.com/Vausito): `overlay_key` ([#240](https://github.com/FiveNine/truekeys/pull/240))
- [voznyiarsen](https://github.com/voznyiarsen): Cartel Heist's cable on the mouse ([#182](https://github.com/FiveNine/truekeys/pull/182)); the mission drone on the mouse ([#218](https://github.com/FiveNine/truekeys/pull/218))

**The bindings editor** is ported from ClearW0lf's truekeys editor, and the button pictures and
keycaps are based on [Kenney](https://www.kenney.nl)'s "Input Prompts". See
[THIRD-PARTY.md](THIRD-PARTY.md) for these and the fonts.

**Players whose reports upstream led to changes here**: [Alecanuto](https://github.com/Alecanuto) (#174), [aleksey-shorikov](https://github.com/aleksey-shorikov) (#154), [andre-proc](https://github.com/andre-proc) (#59, #105), [CharlieR65](https://github.com/CharlieR65) (#168), [Dmgwolf](https://github.com/Dmgwolf) (#248), [DOLPHIN-N1](https://github.com/DOLPHIN-N1) (#194), [gunnakill](https://github.com/gunnakill) (#251), [hbrar0066](https://github.com/hbrar0066) (#211), [hitmark45](https://github.com/hitmark45) (#245), [ISPB1](https://github.com/ISPB1) (#148), [kokhao1-sketch](https://github.com/kokhao1-sketch) (#172), [LoneStarWest-sudo](https://github.com/LoneStarWest-sudo) (#215), [May2Beez](https://github.com/May2Beez) (#97), [mazui-kaz](https://github.com/mazui-kaz) (#190), [PastilKhersi](https://github.com/PastilKhersi) (#253), [PhantomGamers](https://github.com/PhantomGamers) (#92), [Plan-Bi](https://github.com/Plan-Bi) (#171), [PNove0220](https://github.com/PNove0220) (#178), [r32601366](https://github.com/r32601366) (#64), [Roy04431](https://github.com/Roy04431) (#128, #149, #209), [savinienleunis](https://github.com/savinienleunis) (#207), [SEM31337](https://github.com/SEM31337) (#166), [SKAraboss](https://github.com/SKAraboss) (#177), [srcbda](https://github.com/srcbda) (#93), [tachyonFlux](https://github.com/tachyonFlux) (#150), [theendlesswatch](https://github.com/theendlesswatch) (#116), [thefirik-commits](https://github.com/thefirik-commits) (#173), [wHxBoss](https://github.com/wHxBoss) (#233), [Womcataclysm](https://github.com/Womcataclysm) (#197, #198), [xkiragod-glitch](https://github.com/xkiragod-glitch) (#137), [yangchenD2xi](https://github.com/yangchenD2xi) (#186), [zappthed](https://github.com/zappthed) (#151).

**This fork** is kept by [mbeltrao01](https://github.com/mbeltrao01), who also tests it in the game.

The commits of the original project and of the pull requests merged here are in this repository's
history under their authors' own names. The license is unchanged: [GNU GPL v3.0](LICENSE).
