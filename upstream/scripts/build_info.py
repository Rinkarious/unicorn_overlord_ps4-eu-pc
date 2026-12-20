#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
"""Report which Unicorn Overlord build a game folder is, and what this port can do with it.

Reads only sce_sys/param.sfo and eboot.bin (no game data is loaded). Exit 0 when the folder is the
build its title lists (or the title is not gated), 1 when it is not readable or a different build,
2 for bad arguments.

    python scripts/build_info.py <game folder>
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import game_profiles  # noqa: E402


def report(game):
    """(ok, lines) for the console and the tests."""
    game = Path(game)
    seen = game_profiles.observed_identity(game)
    if seen['title_id'] is None:
        return False, [f'Game folder: {game}',
                       'No readable sce_sys/param.sfo with a TITLE_ID: not a PS4 game folder']
    ok, identity = game_profiles.identity_matches(game)
    lines = [f'Game folder: {game}',
             f"Title: {seen['title_id']} (content ID {seen['content_id'] or 'unknown'})"]
    lines += identity
    caps = game_profiles.capabilities(seen['title_id'])
    if caps:
        p = game_profiles.profile(seen['title_id'])
        if p.get('region'):
            lines.append(f"Region: {p['region']}")
        on = [n for n, v in caps.items() if n not in ('renderer', 'hooks') and v]
        off = [n for n, v in caps.items() if n not in ('renderer', 'hooks') and not v]
        lines.append(f"Renderer: {caps['renderer']} (code hooks: {caps['hooks']})")
        lines.append(f"PC options available: {', '.join(on) if on else 'none'}")
        lines.append(f"PC options unavailable: {', '.join(off) if off else 'none'}")
    return ok, lines


def main(argv=None):
    args = sys.argv[1:] if argv is None else argv
    if len(args) != 1:
        print(__doc__.strip())
        return 2
    ok, lines = report(args[0])
    print('\n'.join(lines))
    return 0 if ok is not False else 1


if __name__ == '__main__':
    sys.exit(main())
