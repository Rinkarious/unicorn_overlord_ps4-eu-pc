#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
"""Per-game launch settings for run.py.

`defaults` apply unless the variable is already set; `forced` always apply (they are what the
port was tested with). `native_modules` are the game's own sce_module libraries linked into the
image after libc and Fios2 (link_modules.py). Render resolution is a code patch in the probe for
each game (src/unicorn_render_scale.h).
"""

PROFILES = {
    'CUSA36381': {  # Unicorn Overlord
        # The bundled PSN libraries run natively: their C++ toolkit then reaches the runtime only
        # through the PSN C APIs, which answer as signed out.
        'native_modules': ('libSceNpToolkit2.prx', 'libSceNpCppWebApi.prx', 'libSceJobManager.prx'),
        # The archives as eboot.bin spells them when it opens them (the official packages spell
        # them the same; fan repacks may not, see vw_launcher.dump_files).
        'archives': ('Unicorn.CPK', 'UnicornPatch.CPK', 'Unicorn_US.CPK', 'Unicorn_FR.CPK',
                     'Unicorn_IT.CPK', 'Unicorn_DE.CPK', 'Unicorn_ES.CPK', 'Unicorn_CN.CPK',
                     'Unicorn_TW.CPK', 'Unicorn_KO.CPK'),
        # Switch text mods: the Switch version's language archives hold the same text files
        # (MsgSheet/*.fms). A mod's archive is merged into the ones this version binds (English
        # with the fan patch, else Chinese) instead of being added; its textures (.ftx, NVT on the
        # Switch, GNF here) are left out. The text language japanese binds neither.
        'mod_archive_merge': {
            'archives': ('Unicorn_US.CPK', 'Unicorn_FR.CPK', 'Unicorn_DE.CPK', 'Unicorn_IT.CPK', 'Unicorn_ES.CPK'),
            'into': ('Unicorn_TW.CPK', 'Unicorn_CN.CPK'),
            # The game's own archives for English, French, Spanish, German and Italian text
            # (text languages 1-5, src/probe.c), which the Asia dump lacks: written from the
            # Switch archives of that name in data/languages or a mod (mods.write_slots).
            # vw.ini text_language key -> archive. The one list of these languages in Python;
            # tests/test_languages.py checks the probe's and the menu's lists against it.
            'slots': {'english': 'Unicorn_US.CPK', 'french': 'Unicorn_FR.CPK', 'spanish': 'Unicorn_ES.CPK',
                      'german': 'Unicorn_DE.CPK', 'italian': 'Unicorn_IT.CPK'},
            # The fan English patch's archives: the English slot without a Switch one.
            'english_from': ('Unicorn_TW.CPK', 'Unicorn_CN.CPK'),
            'skip': ('.ftx',),
            # The game's archives with the PS4 textures a Switch one is converted after (fonts).
            'pictures_from': ('UnicornPatch.CPK', 'Unicorn.CPK'),
            # Its story lines mostly come without the line breaks the PS4 boxes need.
            'rewrap': ('MsgSheet/UcScriptMsgConv.fms',),
            # Translations: loose MsgSheet/<Sheet>.json (entry number -> text) or .fms files in a
            # mod, merged into the same archives (docs/MODS.md, Translations).
            'folders': ('MsgSheet',),
            # Switch/PC data mods: UnicornPatch.CPK, Unicorn.CPK, and loose internal CPK folders
            # (Script/*.asb, OTM/*.otm, DbReg/*, GUI/*, Chara/*, ...) are merged into the overlay's
            # UnicornPatch.CPK (mounted above Unicorn.CPK). Switch NVT .ftx textures are converted
            # to PS4 GNF .ftx automatically (unconvertible ones are skipped so PS4 textures stay).
            'data_archives': ('UnicornPatch.CPK', 'Unicorn.CPK'),
            'data_into': 'UnicornPatch.CPK',
            'data_folders': (
                'BattleBG', 'Chara', 'CharaFace', 'CharaImg', 'CharaNpc', 'CharaOp',
                'CoatOfArms', 'DbReg', 'Debug', 'Effect', 'FieldBG', 'Font_4K',
                'GradientMap', 'GUI', 'Help', 'NodeNetworkData', 'OTM', 'Other',
                'Script', 'Sound',
            ),
        },
    },
    # Unicorn Overlord, Europe (CUSA35792): the retail base package 01.00 with the 01.05 update
    # merged in (base package 01.00 + update PKG 01.05). Its dump bundles the same three PSN
    # system libraries as the Asia release (sce_module), and its own language archives are
    # English/French/Italian/German/Spanish; it has no Chinese/Traditional/Japanese archive set,
    # so the Asia text-language slots above do not apply. The port's native renderer and its
    # verified code hooks (src/unicorn_build.h) work on this title; the shadPS4-edition
    # executable remains a fallback. See docs/EU_CUSA35792.md.
    'CUSA35792': {  # Unicorn Overlord (Europe) v01.05
        'name': 'Unicorn Overlord',
        'region': 'Europe',
        # The exact build this profile was checked against (tests/test_game_profiles.py). Another
        # region, update level or repacked eboot is another build: identity_matches() refuses it.
        'identity': {
            'content_id': 'EP0177-CUSA35792_00-UNICORNOVERLORD0',
            'app_ver': '01.05',      # param.sfo APP_VER of the merged dump
            'sfo_version': '01.00',  # param.sfo VERSION: master 1.05 (as the HK 1.05 package)
            'eboot_bytes': 23387464,
            'eboot_sha256': 'ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f',
        },
        # The renderer this build can draw with: the port's native renderer is verified for it;
        # the shadPS4-edition executable (VW_RENDERER=shadps4) remains a fallback.
        'renderer': 'native',
        'native_modules': ('libSceNpToolkit2.prx', 'libSceNpCppWebApi.prx', 'libSceJobManager.prx'),
        'archives': ('Unicorn.CPK', 'UnicornPatch.CPK', 'Unicorn_US.CPK', 'Unicorn_FR.CPK',
                     'Unicorn_IT.CPK', 'Unicorn_DE.CPK', 'Unicorn_ES.CPK'),
    },
}


def profile(title_id):
    return PROFILES.get(title_id or '', {})


def apply(title_id, env):
    """Sets the profile's variables in `env` (a dict, e.g. os.environ)."""
    p = profile(title_id)
    for key, value in p.get('defaults', {}).items():
        env.setdefault(key, value)
    env.update(p.get('forced', {}))


# GCN 3-5 under RADV (Polaris, Vega and their APUs): HiZ depth compression shows black halos
# and missing geometry; RADV_DEBUG=nohiz avoids it at some cost (found by bbport, its #54, #99).
NOHIZ_CHIPS = ('TONGA', 'ICELAND', 'CARRIZO', 'FIJI', 'STONEY', 'POLARIS', 'VEGA', 'RAVEN', 'RENOIR')


def radv_nohiz(env, device_name):
    """RADV_DEBUG=nohiz for the game's GPU when it needs it, unless RADV_DEBUG is the user's or
    VW_AUTO_NOHIZ=0. Returns whether it was set."""
    if env.get('VW_AUTO_NOHIZ', '1') == '0' or env.get('RADV_DEBUG'):
        return False
    if any(f'(RADV {chip}' in (device_name or '') for chip in NOHIZ_CHIPS):
        env['RADV_DEBUG'] = 'nohiz'
        return True
    return False


def device_name(probe):
    """The game's GPU name from vwport --gpu-device, or ''."""
    import subprocess
    try:
        out = subprocess.run([str(probe), '--gpu-device'], capture_output=True, text=True,
                             timeout=20, creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0)).stdout
    except (OSError, subprocess.SubprocessError):
        return ''
    return out.strip().partition('\t')[2]


# The port's PC-only code hooks (address patches; see src/unicorn_*.h and
# docs/EU_CUSA35792.md). A listed build gets only the features verified for its executable;
# the shadPS4-edition executable remains a fallback renderer.
PC_ONLY_FEATURES = ('render_resolution', 'aspect_ratio', 'options_rows', 'button_icons',
                    'exit_game_menu', 'mouse_cursor', 'text_language', 'gameplay_patches')
# Verified features per build whose code hooks were checked against its executable. The EU build
# has no Asia text-language archives, so its text_language slot stays off. For both builds
# gameplay_patches means the port's verified in-engine gameplay code patches (Unlock True Zenoiran,
# Imperfect/Hidden Battle Preview, Battle Timer Freeze). External shadPS4/GoldHEN XML patches and
# Switch gameplay translation mods remain CUSA36381 v01.04 only (scripts/patches.py).
EU_VERIFIED_FEATURES = ('render_resolution', 'aspect_ratio', 'options_rows', 'button_icons',
                        'exit_game_menu', 'mouse_cursor', 'gameplay_patches')
HOOKED_BUILDS = {'CUSA36381': PC_ONLY_FEATURES, 'CUSA35792': EU_VERIFIED_FEATURES}
# Identity fields observed_identity() reads, in report order: (key, label).
IDENTITY_FIELDS = (('title_id', 'TITLE_ID'), ('content_id', 'CONTENT_ID'), ('app_ver', 'APP_VER'),
                   ('sfo_version', 'VERSION'), ('eboot_bytes', 'eboot.bin bytes'),
                   ('eboot_sha256', 'eboot.bin SHA-256'))


def build_identity(title_id):
    """The verified identity of the build listed for `title_id`, or {} when the title has no
    listed identity (not a gated build)."""
    return dict(profile(title_id).get('identity', {}))


def capabilities(title_id):
    """What a build can use: {} for a title with no profile. Builds outside HOOKED_BUILDS get no
    PC-only code hooks; a listed build gets only the features verified for its executable."""
    p = profile(title_id)
    if not p:
        return {}
    hooked = title_id in HOOKED_BUILDS
    verified = HOOKED_BUILDS.get(title_id, ())
    caps = {name: name in verified for name in PC_ONLY_FEATURES}
    caps['renderer'] = p.get('renderer', 'native')
    caps['hooks'] = 'verified' if hooked else 'none'
    return caps


def observed_identity(game):
    """Identity fields read from a game folder: param.sfo (TITLE_ID, CONTENT_ID, APP_VER, VERSION)
    and eboot.bin (size, SHA-256). Unreadable fields stay None."""
    import hashlib
    from pathlib import Path
    game = Path(game)
    seen = {'title_id': None, 'content_id': None, 'app_ver': None, 'sfo_version': None,
            'eboot_bytes': None, 'eboot_sha256': None}
    try:
        from prepare import sfo
        values = sfo((game / 'sce_sys' / 'param.sfo').read_bytes())
        for key, field in (('TITLE_ID', 'title_id'), ('CONTENT_ID', 'content_id'),
                           ('APP_VER', 'app_ver'), ('VERSION', 'sfo_version')):
            seen[field] = values.get(key)
    except (OSError, ValueError, ImportError):
        pass
    try:
        data = (game / 'eboot.bin').read_bytes()
        seen['eboot_bytes'] = len(data)
        seen['eboot_sha256'] = hashlib.sha256(data).hexdigest()
    except OSError:
        pass
    return seen


def identity_matches(game, expected=None):
    """(ok, lines): does `game` hold exactly the build its TITLE_ID lists? `expected` overrides the
    listed identity (tests). ok is None when the title lists no identity (not gated). A listed
    build with other param.sfo values or another eboot.bin is refused (False): every number in
    the profile was checked against that one build."""
    seen = observed_identity(game)
    if expected is None:
        listed = build_identity(seen['title_id'])
        if not listed:
            return None, [f"{seen['title_id'] or 'unknown title'}: no build identity listed (not gated)"]
        expected = listed
    lines, ok = [], True
    for field, label in IDENTITY_FIELDS:
        if field not in expected:
            continue
        if seen[field] != expected[field]:
            ok = False
            lines.append(f'{label}: expected {expected[field]}, found {seen[field]}')
    if ok:
        lines.append(f"{seen['title_id']} {seen['app_ver']}: matches the listed build "
                     f"(eboot.bin SHA-256 {seen['eboot_sha256']})")
    else:
        lines.insert(0, f"{seen['title_id']} {seen['app_ver']}: NOT the build this port was checked against")
    return ok, lines
