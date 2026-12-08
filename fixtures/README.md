# Fixtures

Real configuration files used by the test suite and the development preview.

`f2up/` comes from a GOG install with the Fallout 2 Unofficial Patch applied. The `ddraw.ini` there is
sfall 3.3, which predates the `[Debugging]` and `[Interface]` sections that 4.x added - useful coverage for
settings whose section does not yet exist in a given install.

`fo2tweaks/mods/fo2tweaks.ini` is the ini FO2tweaks' release ships, verbatim. The `f2mod.yml` beside it is
not the mod's own: FO2tweaks publishes no manifest yet, so this one is written here against the real ini,
describing the settings that ini actually holds. The preview and the settings tests read both, which is what
keeps the surface honest about the mod even though the document is ours - but it is not evidence of what the
format looks like in the wild, and it moves when the mod's own arrives.

`upu/mods/upu.ini` and `rpu/mods/rpu.ini` are the inis UPU v34 and RPU v2.4.34 ship, verbatim, read out of
their release archives. UPU's is also the one both RPU lines ship, and RPU's is the same in 2.3.34. The
manifests the index sources carry for those mods (`index/sources/`) describe them, and a test holds each
description to these files.

`index/` is the mod index as it would be built: `sources/` the maintainers' source files, `github/` GitHub's
answers for the followed repositories captured and trimmed, and `v1/index.json` the index built from both,
which a test holds the indexer to. `preview/index.json` is the same build with FO2tweaks described by
`fo2tweaks/f2mod.yml`, which the browser preview serves.

`manifests/` is the odd one out: not copies of anything but specimens written here, one per shape the mod
manifest format takes, each with a `.json` sibling holding what it must parse to. They are what makes the
format's append-only promise a test - a change that alters what an already-published manifest means fails one
of them. Their quoting and flow style are part of what is pinned, so leave both alone.

`help-links.json` is the cases a part's `help` is cut into links by. The backend opens the link at a position and
the interface draws the links, each by its own code, and both are held to these cases.

The rest are plain text configuration files, not game assets. Keep them byte-for-byte as they came off a real
install - the round-trip tests assert exact reproduction.
