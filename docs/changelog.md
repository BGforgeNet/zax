# Changelog

### Unreleased

A part's help can now link to what the part needs: each `https` address in it opens in the browser. The screen
before the download shows the help of each part an upgrade keeps, where it listed software needs before. The
manifest field `needs.software` is gone: state such needs in the part's `help` instead.

### 0.8.3

Before anything is downloaded, installing a mod now shows what it will change and what it needs:

- each setting the mod needs changed, with its value now and the one it gets - ZAX sets it on install and puts it
  back once no installed mod needs it;
- each part's download size, and the total for the parts chosen;
- software the mod or a part needs that ZAX does not install, such as an audio decoder, with a link to it.

### 0.8.2

Fixed "program not found" when starting the game on Windows with ZAX installed outside the game folder.

### 0.8.1

Mod installation previews now say when existing INI settings will be merged and backed up.

### 0.8.0

Rewritten. ZAX is now a desktop application rather than a Python program run from a terminal, and it manages
mods as well as settings.

- **Every setting in one place.** `fallout2.cfg`, `f2_res.ini` and sfall's `ddraw.ini` are edited through one
  interface, with each setting shown as the control it deserves - a toggle, a dropdown, a slider, a key. A
  setting that depends on another says so and greys out until that one is right, and two that contradict each
  other say which. Search covers all three files at once and takes you to where a setting lives.
- **Keys the catalog does not describe still appear**, read from the file with their own comments as help, so
  a component newer than this release is editable rather than invisible.
- **Your files are edited, not rewritten.** Comments, spacing, ordering and line endings survive: changing one
  setting rewrites one line.
- **Mods.** Install, upgrade and remove mods published as releases, with their settings edited like the game's
  own. Upgrades keep the changes you made to a mod's ini rather than overwriting them, an interrupted install
  can be resumed or put back exactly, and removal deletes only what was recorded as installed. A mod's row says
  what it is and who wrote it, and opens its forum thread or its home page where the release publishes one. The
  mods come from one index ZAX's maintainers keep, so a newly followed mod or release appears without a ZAX
  update, and every download is checked against the digest the index states for it.
- **Big mods too.** Restoration Project and the Unofficial Patch install through their own installers. On
  Windows that installer's own window opens, where you pick your language and anything else it offers. ZAX
  points it at the right folder, waits, and takes over again when it finishes - and says so if you close it
  rather than treating that as a failure. The Restoration Project's 2.3 and 2.4 lines are two entries
  rather than one: each updates within its own line, and only one of them installs on any game. Once
  installed, their own options - Goris's de-robing speed, merchant restocks, Marcus's armor and the rest - are
  edited like any other setting. Fallout et tu
  builds a second game beside this one out of your own copy of Fallout 1, and joins the game list when it is
  done. It is installed once and never updated in place: where one is already there - a folder in this game, or
  a Fallout et tu installation on the list - the row says so rather than offering to unpack a release over it,
  since Fallout et tu publishes no update of any kind and one laid over an install would overwrite the mod's
  own configuration and load order.
- **An older release, where you want one.** Every mod row can install a version other than the newest the index
  lists - never one below what is already installed, which a base mod's installer has no way to undo.
- **What a release offers is asked before it downloads.** A mod publishing variants or add-ons asks which you
  want, and carries the answer to the next upgrade.
- **Load order.** Reorder and enable mods, see which installed mod each entry belongs to, sort to a
  recommended order, and forget entries whose files are gone. A mod that states what it overrides and what
  overrides it is placed by what it says, alongside the orders the Restoration Project and the Unofficial
  Patch publish.
- **sfall updates.** See the installed version, update to the latest or to a version you pick, and keep your
  `ddraw.ini` settings - the release's own defaults are merged in, so new keys arrive and your choices stay.
- **Alternative engines.** Fetch Fallout II Community Edition or Fallout Fission and run either alongside the
  game's own engine - no Wine needed on Linux or macOS, since they are native builds. The Engines tab is about
  the machine rather than one game: a build fetched once is offered to every game folder, and reaches a folder
  the first time that folder runs it or when you pick it for that game.
- **More than one build of an engine.** Keep several, and choose which one each game uses on the Engines tab,
  where every card shows the selected game's build - or pick one as you run it from the arrow beside Run in CE.
  Games follow the newest build you hold until you choose otherwise, a game you pin to an older build stays on
  it, and Follow latest takes it back.
- **Update checks run at startup.** What ZAX, sfall, the engines and the mod index have published is asked for
  when the window opens rather than waiting on a Check button - once, since none of it depends on which game is
  selected. Switching games only re-checks that game's folder. A machine that cannot reach any of it is left as
  it was: the versions read as unchecked, and the buttons still ask.
- **Bug reports in one archive.** Configs, the game's logs, listings of the folder and of `mods/`, the load
  order, ZAX's own log, what Wine printed where the game runs under it, and any savegames you choose. Wine is
  kept quiet for normal play and says its piece again once you turn full debugging on.
- **ZAX's own log says what each line is** - a scan, a download that had to be retried, something that failed -
  so the line that explains a problem stands out from the ones around it. It is trimmed to its most recent half
  once it passes a megabyte, saying in the file where the older lines were, and can be cleared outright.
- **Closing while ZAX is working asks first**, naming what is running, since ending an install or a save part
  way through can leave the game folder in the middle of it.
- **Runs from anywhere.** Windows, Linux and macOS builds, none of them installers. A `data` directory beside
  the executable makes a copy portable, settings and all.
- **Try it without a game.** Opened in a browser, the interface edits a bundled fixture; anything that would
  reach the network or start a program says so instead of pretending.

Earlier releases were the Python implementation, and are on the
[releases page](https://github.com/BGforgeNet/zax/releases).

### 0.7

Maintenance release, dependencies updates.

### 0.6

Fixed ZAX displayed version.

### 0.5

- Fixed Troubleshooting tab not updating on game switch.
- Published to PyPi.

### 0.4

- Disabled tabs when there's no games or configs are missing.

### 0.3

- Fixed window icons.
- Added game type detection, icons to game list.

### 0.2

Added theme selector.

### 0.1

Initial release.
