<div align="center">

<img src="assets/pixel-pet.png" width="96" alt="Pixel Pet icon">

# Pixel Pet

**A tiny pixel pet that lives on your desktop and keeps you on task.**

[![Latest release](https://img.shields.io/github/v/release/Shreeniwas1/pixel-pet?label=release&color=8fd18c)](https://github.com/Shreeniwas1/pixel-pet/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/Shreeniwas1/pixel-pet/build.yml?branch=main&label=build)](https://github.com/Shreeniwas1/pixel-pet/actions/workflows/build.yml)
[![Downloads](https://img.shields.io/github/downloads/Shreeniwas1/pixel-pet/total?color=f5a3c7)](https://github.com/Shreeniwas1/pixel-pet/releases)
[![Platforms](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-555?logo=windows&logoColor=white)](#install)
[![Made with Rust](https://img.shields.io/badge/made%20with-Rust-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Code: GPL-3.0](https://img.shields.io/badge/code-GPL--3.0-blue)](LICENSE)
[![Art: CC BY 4.0](https://img.shields.io/badge/art-CC%20BY%204.0-lightgrey)](LICENSE-ART.md)

**[Download](https://github.com/Shreeniwas1/pixel-pet/releases/latest)** ·
[Website](https://pixel-pet.pages.dev) ·
[Demo video](media/pixel-pet-demo.mp4) ·
[Make your own characters](docs/PACKS.md)

Free and open source. One small program, no installer, no account, no telemetry.

<img src="media/desktop-tasks.png" alt="Pixel Pet on a desktop beside its task list" width="820">

</div>

## New in 1.0.6

- **A welcome tour.** On first run a short guided tour shows you around, page by page, and has you try the main
  things for real (open the hub, add a task, start focus). Replay it any time from Settings.
- **Games.** Catch, Runner, Memory and Whack-a-Bug, from the hub or the PLAY button in a break. No clock: each goes
  on, faster and faster, until your last heart is gone, and keeps your top five scores. Up to 30 XP a day.
- **A character from a photo.** In the character maker, PHOTO turns a picture of your pet (or you) into a pixel
  character you can touch up, give moves and keep.
- **Levels all the way to 100.** Something new comes at least every six levels: ten new hats (pirate, chef, grad
  cap, knight, antenna, dragon horns, jester, star, phoenix and a legend crown at 100), eight new things for the
  pet's room, trails that follow it as it walks (sparkles, hearts, notes, rainbow, gold stars) and a title every ten
  levels. A level with nothing new brings a surprise, and round levels are a party.
- **A history page in Stats.** A heatmap of thirteen weeks of focus, this week against last week, your records, and
  when your day starts and ends. The mouse counts as well as the keyboard, and so does a film playing.
- **AI tokens in Stats without the bubble.** The Stats window always shows them; the option only switches the bubble.
- **Pets that move like themselves.** The UFO and the ghost hover: thrown or dropped they stay level and settle
  down gently instead of tumbling. The astronaut floats in low gravity, turning slowly like on a spacewalk. The
  penguin waddles, the bunny and the frog hop, and Mochi squishes and springs as it goes.

## New in 1.0.5

- **Throws come down smoothly.** The pet no longer jumps partway down after you throw it.
- **Food is never lost in mid-air.** Food given while the pet is flying is served once it lands, and food beside
  the pet stays where it was when you throw the pet.
- **Stats fits its window.** No more cut-off right side after a move to another monitor. Resize it from any edge or
  corner; made tall and narrow it turns to one column, and it remembers its size.
- **Updates in Settings.** A card at the top of Settings shows your version, checks for a new one, and turns green
  when an update is ready.
- **A click opens the hub.** Left click now opens the pet's hub. Hitting is still there under Settings > Behaviour >
  Left click, and kept if you had it on.

## New in 1.0.4

- **Feed it from your mouse.** Press `Ctrl+Alt+E` and the food falls from the pointer. The pet runs over and
  eats it, and jumps down from a window to get to it.
- **Smoother moves.** Every character blends from one move into the next instead of jumping, turns round with
  a little squash, bounces as it walks, and shifts its weight and blinks at its own pace while it stands.
- **Block distractions.** In a focus round, sites you choose (Instagram, YouTube, Reddit, X and ten more, or any
  you add) are covered until the round is over, with a button to close the tab and one five-minute pass. Work in
  the same browser, like a course or LeetCode, stays open.
- **Silence notifications** while a round runs (Windows), and turn them back on afterwards.
- **A word at the end of each round**: how long it was, which programs had your time, and how often the pet had
  to nudge or block.
- **A focus ring in minimal mode**, a ring of dots around the small pet's feet that fills up as the round goes on.
- **Calm focus.** During a round the pet sits down with a book and looks up now and then, a small bubble keeps
  the time, and a second pet reads along.
- **Breathe.** One, three or five minutes of guided breathing with the pet, counted in Stats, which now has two
  columns instead of one tall stack.
- **Moves of your own.** The character maker has a MOVE tab: put up to six poses in a row, choose a speed, and
  your character does it as one of its tricks.
- **Export a character** from the maker as a `.petpack` file to give to a friend.

<table>
<tr>
<td width="50%"><img src="media/focus-block.png" alt="A distracting site covered during a focus round"></td>
<td width="50%"><img src="media/maker-move.png" alt="The MOVE tab of the character maker"></td>
</tr>
<tr>
<td align="center"><sub>A blocked site in a focus round</sub></td>
<td align="center"><sub>Making a move in the character maker</sub></td>
</tr>
</table>

## What it does

### Stay on task

- **Smart tasks.** Type like you talk: `call mom tomorrow 5pm`, `stretch in 45m`, `standup weekdays 9:30`,
  `team sync every monday 10am`. Tasks can have subtasks.
- **Focus timer.** Pomodoro presets, a daily goal, streaks and a weekly recap. In a round the pet sits down with a
  book and looks up now and then to check you are still at it, and a small bubble says how many minutes are left.
  The stats show your best time of day to focus.
- **Nudges and blocking.** Drift off to a distracting site or app and after twenty seconds the pet tells you how
  much of the round is left, or covers it if you asked it to block (Settings > Timer, breaks, quiet > Block
  distractions).
- **Do not disturb.** For half an hour, an hour, two, or until the morning, and by itself in focus rounds and
  meetings. The pet keeps its own chatter for later; your tasks and meetings still come.
- **Calendar reminders.** Add a calendar file, or the private link of Google Calendar or Outlook, and it tells you
  before things start.
- **Screen time.** Which programs you had in front today and for how long, with the average per day. Time away
  from the keyboard does not count.
- **History.** A heatmap of thirteen weeks of focus, this week against last week, personal records, and when your
  day usually starts and ends.
- **Build watcher.** Cheers when GitHub Actions pass and reels when they fail. Your own scripts can tell it too:
  `pixel-pet --tell pass my tests`.
- **Coding buddy.** Types along when you do, thinks while Claude Code works, and tells you when it is done or asks
  something. It never sees what you type.
- **AI token counter.** Today's and the last 7 days' tokens from Claude Code, Codex and OpenCode, read from the logs
  already on your PC. They are always in Stats; the bubble is up to you.

### Look after yourself

- **Breaks.** Water, eyes, standing up and posture, each on its own timer, never in a focus round.
- **Breathe.** One, three or five minutes of guided breathing: the pet closes its eyes and swells and settles with
  you (in 4, hold 4, out 6).
- **Knows your PC.** Sweats under load, droops when the battery is low, perks up when plugged in, and tells you when
  a drive is nearly full. Network speed, CPU and memory can sit in a bubble beside it.

### A pet that is alive

- **Hands on.** Stroke it, pull it until it stretches, pick it up and throw it. A click opens the hub; set left click to hit and it goes dizzy.
- **Feed it.** Pizza and coffee for people, fish for the cat, fuel and nitro for the car. Coffee and nitro make it run.
- **Plays with you.** Throw the ball and it fetches. Give it a friend and they visit, dance and chase each other.
  Four short games (Catch, Runner, Memory, Whack-a-Bug) give it XP as you play.
- **Gets about.** Walks on your windows if you let it, and to your other monitors: across, up stairs or a ladder,
  or down under an umbrella. Heroes fly, leap, swing or step through a portal instead.
- **Dances to your music.** On Windows it reads the loudness meters (never the sound itself) and moves on the beat.
  The hub shows what is playing, with play, pause and skip.
- **Day, night and the seasons.** It yawns in the evening and sleeps in a nightcap. Snow, leaves, petals or fireflies
  drift past, it wears a scarf in winter, and a party hat on birthdays and New Year.
- **A garden and a room.** Water three pots once a day and a seed flowers on the fourth. Flowers go on the shelf in
  the pet's room, which fills up as it levels.
- **Levels up to 100.** Looking after it earns experience. Levels bring hats, things for its room, trails that follow
  it, titles, and surprises on the way.

### Make it yours

- **Forty characters.** Sixteen pets (Cat, Dog, Mochi, Agent, Super Car, Robot, Penguin, Dino, Ghost, Ninja,
  Astronaut, Bunny, Frog, UFO, Coder, Truck) and twenty-four heroes and villains of our own, each with powers.
- **Character maker.** Draw a pet, or start from a photo, choose its power, tricks, voice and a move of its own,
  then keep it or export it.
- **Character packs.** Get more from the gallery or import a `.petpack` file. A pack is a text file you can
  write yourself: [how to](docs/PACKS.md).
- **Quick tools.** A calculator, five pages of notes, clipboard history (off until you switch it on), VS Code, and a
  quick launch list of your own apps, folders and links (drop them on the pet).
- **Five themes**, minimal mode (a half-size, quiet pet), a tray icon, and options for walking, tricks, gravity,
  sounds, what a click does and when it sleeps. It hides for fullscreen apps and games and never steals focus.

![The heroes and villains](media/heroes.png)

| Tasks | Stats | Hub |
|---|---|---|
| ![Task window](media/tasks.png) | ![Stats window](media/stats.png) | ![Pet hub](media/hub.png) |

![The sixteen pets](media/cast.png)

<details>
<summary>The hub in all five themes</summary>

![The hub in all five themes](media/themes.png)

</details>

## Install

### Windows

1. Download the Windows zip from [Releases](https://github.com/Shreeniwas1/pixel-pet/releases/latest) and unzip it
   anywhere.
2. Run `pixel-pet.exe`. The pet appears in the bottom-right corner and introduces itself.

The app is not code-signed yet, so SmartScreen may warn on first run: choose **More info**, then **Run anyway**.
To uninstall, close the pet and delete the exe and the files starting with `pixel-pet` in `%APPDATA%`.

### Linux

Unpack the `.tar.gz` and run `./pixel-pet`, or `./install.sh` to add it to your applications menu. It is one file
that runs on any distribution. It needs an X server; Wayland desktops run it through XWayland, where it only sees
windows that run there too.

### macOS

Unzip and move **Pixel Pet** to Applications. It lives in the menu bar and has no Dock icon. The copy is not signed
with a Developer ID yet, so allow it once under **System Settings > Privacy & Security > Open Anyway**. Where the
shortcuts say Alt, a Mac has **Option**.

<details>
<summary>What works differently on Linux and macOS</summary>

- What is playing comes from Music and Spotify on macOS (it asks once before the pet may pause them), and from any
  MPRIS player on Linux.
- The Linux tray icon needs a tray that speaks StatusNotifierItem (KDE does, GNOME with an extension).
- Windows only for now: blocking distractions, silencing notifications, and OpenCode's tokens.

</details>

## Getting started

The first time it runs, a welcome tour shows you around. The short version:

1. **Click the pet** to open its hub. Everything is in there: PET, LOOKS, WORK, TOOLS, SHOW and SETTINGS.
2. **Add a task** with Ctrl+Alt+T and type like you talk: `call mom tomorrow 5pm`. It reminds you on time.
3. **Focus** with Ctrl+Alt+F: a pomodoro timer with your tasks beside it. The pet reads quietly while you work.
4. **Look after it.** Feed it (Ctrl+Alt+E drops food at your mouse), water its garden, play its games. It all earns
   XP, and levels bring hats, things for its room and trails.
5. **See how you did** with Ctrl+Alt+S, and make it yours under LOOKS: forty characters, five themes, or your own.

Too much pet? Ctrl+Alt+M makes it small and quiet, Ctrl+Alt+H hides it. The tour is under **Settings > Keys and
startup > Replay intro**. On a Mac, Ctrl+Alt is Ctrl+Opt.

## Hotkeys

All of them can be changed under **Settings > Keys and startup > Shortcut keys**.

| Keys | Action |
|---|---|
| `Ctrl+Alt+T` | add a task |
| `Ctrl+Alt+F` | focus mode |
| `Ctrl+Alt+S` | stats window |
| `Ctrl+Alt+M` | minimal mode |
| `Ctrl+Alt+H` | hide or show the pet |
| `Ctrl+Alt+P` | pet hub (or click the pet) |
| `Ctrl+Alt+E` | drop food from the mouse pointer |
| `Ctrl+Alt+K` | calculator |
| `Ctrl+Alt+N` | notes |
| `Ctrl+Alt+D` | VS Code |
| `Ctrl+Alt+V` | clipboard history |
| `Ctrl+Alt+Q` | close the pet (or start it, if you turn that on) |

## Privacy

Everything stays on your PC. There is no account and no telemetry.

- The speed bubble reads your system's own traffic counters.
- The coding buddy reads Claude Code's log on your PC to see who spoke last.
- Window titles are only compared with lists: film sites, for hiding, and in a focus round the sites you chose to
  be nudged about or blocked. Screen time keeps program names and minutes, never titles, for thirty days.
- Silencing notifications only switches Windows' own "do not disturb" on and off. The pet turns it off only if it
  was the one that turned it on.
- The clipboard history is off until you switch it on, lives only in memory, and leaves out what password managers
  mark as secret.
- For drives it reads only free space; for downloads, only names and sizes in your Downloads folder.

The app asks the internet for these things, and only these:

| What | When | Who is asked |
|---|---|---|
| Newer versions | once a day, if you said yes; or **Look now** | GitHub |
| Pack gallery | when you open its page | GitHub |
| Build watcher | while you watch a repository | GitHub, with your token if you gave one |
| Calendar links | every 15 minutes, if you added one | the address of that link |

Calendar links and the GitHub token are locked with your Windows account, or kept in the macOS keychain or the
Linux keyring. Settings live in `%APPDATA%` (`~/.config/pixel-pet` on Linux, `~/Library/Application Support/Pixel Pet`
on macOS).

## Footprint

The Windows download is a zip of about 1 MB holding one exe of about 3 MB. An animated pet takes about 0.6% of
one CPU core standing and 2% walking and playing; a friend doubles that, and heroes showing off their powers take
about 2.6%.

<details>
<summary>How the first numbers were measured</summary>

On Windows 11 (Core i9-13900H), with the pet idle and the info bubble on, sampled for a minute, before the pets
could move: about 17.6 MB working set (4 MB private) and 0.02% CPU.

![Terminal sampling pixel-pet.exe for a minute](media/resource-usage.png)

</details>

## Build from source

Needs [Rust](https://rustup.rs).

```
cargo test
cargo build --release
```

`scripts\package.ps1` runs the tests, builds the release exe and zips it into `dist\`. On Linux and macOS,
`src/port/` answers the Windows calls the rest is written against, and `scripts/package-linux.sh` and
`scripts/package-macos.sh` make the packages.

The code is plain Win32 and GDI with two dependencies (`windows-sys`, `ruzstd`). Start at `src/main.rs`. Pets are
small pixel grids in `src/cast.rs`, the heroes are a pack (`assets/heroes.petpack`, read by `src/pack.rs`), powers
are in `src/powers.rs`, movements in `src/anim.rs`, food in `src/food.rs` and hats in `src/wardrobe.rs`, so a new
pet, trick, snack or hat is a good first contribution. `PET_SHEET=folder cargo test contact_sheet -- --ignored`
draws them all.

## Licence

Code: [GPL-3.0-or-later](LICENSE). Pixel art: [CC BY 4.0](LICENSE-ART.md). Third-party notices: [NOTICE.md](NOTICE.md).

Made by Shreeniwas ([@Shreeniwas1](https://github.com/Shreeniwas1)) and Veer Pratap Singh
([@VeerDev-hub](https://github.com/VeerDev-hub)), who hold the copyright together. Pixel Pet is free and open source,
and stays that way.
