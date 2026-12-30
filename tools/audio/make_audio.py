"""음악 · 환경음 · 효과음 파일 만들기(docs/decisions/0296 · 0303 · 0304 · 0317 — 첫 게임 nail `tools/audio/make_audio.py`의 꼴). 이 파일의 표가 원본이고,
산출물(`assets/music/<이름>.ogg` — 네이티브 바이너리에, `<이름>.mp3` — 웹이 따로 받는다 · `assets/sfx/<이름>_<n>.ogg|mp3` — 둘 다
바이너리에)을 커밋한다. 받은 원본은 커밋하지 않는다
(`assets/vendor/audio/` — gitignore).

  python3 tools/audio/make_audio.py check [열쇠…]      출처를 다시 열어 라이선스가 표와 같은지(곳마다 — OpenGameArt 칸 · Archive licenseurl ·
                                                       BigSoundBank License 줄 · Incompetech FAQ · Scott Buckley 곡 페이지의
                                                       라이선스 줄과 표기 줄) · 받는 주소가 그 곳에 있는지
  python3 tools/audio/make_audio.py fetch [폴더] [열쇠…]  원본을 받는다(기본 assets/vendor/audio — 있는 것은 건너뛴다, 열쇠를 주면 그 출처만)
  python3 tools/audio/make_audio.py build [폴더] [이름…]  변환(이름을 주면 그 줄만) — 줄마다 길이 · 크기 · LUFS · 300Hz 위의 몫을 찍는다
  python3 tools/audio/make_audio.py report             산출물 크기를 예산(0295 5.4절 · 효과음 0303)과 견준다

ffmpeg(libvorbis · libmp3lame)와 numpy가 있어야 한다. 7z 묶음(마른 잎)은 `py7zr`(pip) 또는 `7z`.

- 형식(0295 5.3절, KB `reference/macroquad/audio.md`): 44.1kHz(엔진은 다른 표본율을 가까운 점으로 다시 재서 거칠다). 네이티브는 ogg만
  풀고 통째로 f32 스테레오로 쥔다(1분 ≈ 21MB) — 그래서 고리는 짧게. 웹은 mp3(Safari의 ogg는 판마다 다르다).
- 크기는 **LUFS**(BS.1770 — ffmpeg `ebur128`의 통합 값)로 맞춘다. 0295는 첫 게임의 값(곡 −19dB RMS · 환경음 −24dB RMS)을 적었지만, 고른
  소리들의 대역이 크게 달라(300Hz 위의 몫 0.04 ~ 1.0) RMS로 맞추면 귀에는 어긋난다 — 같은 −19dB RMS에서 문지기 2단계 곡(낮은 대역이
  많다)이 1단계 곡보다 1.6 LU 작았고, 숲 환경음(귀뚜라미 · 새)이 성소보다 4 LU 컸다(0296). −15 LUFS는 고른 스테레오 곡의 −19dB RMS 언저리다.
- 곡: 스테레오 · **−15 LUFS** + 미리 보는 리미터(봉우리 −1dBFS) · 앞뒤 5ms. 고리가 아닌 곡은 끝의 빈 곳을 자른다.
- 짧은 곡(스팅): 앞뒤 빈 곳을 자르고 같은 −15 LUFS + 리미터, 끝을 줄인다.
- 환경음: 모노 · 겹을 섞은 뒤 **−26 LUFS**(드문 봉우리는 누르지 않고 봉우리 −1dBFS에서 멈춘다 — 물방울이 뭉개지지 않게, 그래서 못 미치는
  고리도 있다).
  바탕(`bed`)은 긴 녹음의 한 구간 또는 고리 파일 전체를 **끝 → 처음 교차**(같은 힘)로 이어 고리로 만들고, 짧은 조각(`at`)은 그 위에 흩는다
  (자리 · 크기는 표 — 같은 간격으로 두지 않는다). 겹끼리의 크기는 K 가중(귀의 감도 — BS.1770의 거르개) 수준으로 맞춘 뒤 표의 dB.
- 효과음(0303): 모노 · 첫 어택부터 · 가장 큰 50ms의 K 가중 크기를 옛 맞힘 소리에 맞춘다(리미터는 6dB까지) · 한 이름의 변형은 같은 크기로.
  CC-BY 출처는 `credit`(표기 줄)을 지니고, 그 줄이 게임의 크레딧(i18n `set_credits_d` — 설정의 "크레딧" 줄)과 `assets/LICENSES.md`에 그대로 있는지 시험이 본다.
- **300Hz 위의 몫이 0.12 아래면 경고**(폰 · 핸드헬드 스피커에서 거의 안 들린다 — 0295).
- 표를 고치면 그 줄을 다시 만들고 `src/music.rs`의 `Track::file` · `assets/LICENSES.md`를 함께 고친다. 새 출처는 `check`가 통과해야 넣는다.
"""
import glob
import html
import json
import os
import re
import subprocess
import sys
import time
import urllib.parse
import urllib.request
import zipfile

# `report`는 파일의 크기만 본다 — CI의 러너에는 numpy가 없을 수 있다(deploy-web.yml).
try:
    import numpy as np
except ImportError:
    np = None

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
VENDOR = os.path.join(ROOT, "assets", "vendor", "audio")
OUT = os.path.join(ROOT, "assets", "music")
SFX_OUT = os.path.join(ROOT, "assets", "sfx")
SR = 44100
PEAK = 10 ** (-1 / 20)
MUSIC_LUFS = -15.0
AMB_LUFS = -26.0
PHONE_FLOOR = 0.12
UA = "Mozilla/5.0 (X11; Linux x86_64) make_audio.py"
OGA = "https://opengameart.org/content/"
OGA_FILES = "https://opengameart.org/sites/default/files/"
ARCHIVE = "https://archive.org/download/"
BSB = "https://bigsoundbank.com/"
CC0_URL = "https://creativecommons.org/publicdomain/zero/1.0/"

# 출처(모두 CC0 1.0 — OpenGameArt 페이지의 라이선스 칸이 CC0 **하나뿐**인 것만, 0295 3절). `get` = 받는 파일(페이지에 걸린 주소 그대로),
# `checked` = 마지막으로 페이지를 열어 확인한 날. 묶음(zip · 7z)은 받은 뒤 <폴더>/<열쇠>/x/에 푼다.
# 받는 주소가 페이지에 그대로 걸린 출처만 싣는다 — 단추가 그때마다 서명한 주소를 내주는 곳(kenney.nl)은 이 표로 다시 받을 수 없어 뺐다(0296).
SOURCES = {
    "cathedral": dict(page=OGA + "cathedral-in-the-forest-ambient-loop", title="Cathedral in the forest (ambient loop)",
                      author="congusbongus", get=[OGA_FILES + "forest_2_0.ogg"], checked="2026-12-01"),
    "battle-theme": dict(page=OGA + "battle-theme-0", title="Battle Theme", author="Wolfgang_",
                         get=[OGA_FILES + "Battle.mp3"], checked="2026-12-01", note="You do not have to credit me."),
    "jrpg-evil": dict(page=OGA + "jrpg-pack-3-evil", title="JRPG Pack 3 Evil", author="SubspaceAudio(Juhani Junkala)",
                      get=[OGA_FILES + "JRPG%20Music%20Pack%20%233%20%5BEvil%5D%20by%20Juhani%20Junkala.zip"],
                      checked="2026-12-01"),
    "sad-clips": dict(page=OGA + "game-over-sad-short-music-clips", title="Game Over Sad Short Music Clips",
                      author="Robin Lamb",
                      get=[OGA_FILES + f"sadending{i}.ogg" for i in (1, 2, 3)], checked="2026-12-01"),
    "dark-stinger": dict(page=OGA + "dark-stinger-1", title="Dark Stinger 1", author="Kresiek The Furry",
                         get=[OGA_FILES + "dark_stinger_0.ogg"], checked="2026-12-01"),
    "dungeon-ambience": dict(page=OGA + "loopable-dungeon-ambience", title="Loopable Dungeon Ambience",
                             author="JaggedStone", get=[OGA_FILES + "dungeon_ambient_1_0.ogg"], checked="2026-12-01"),
    "wind1": dict(page=OGA + "wind1", title="wind1", author="Luke.RUSTLTD", get=[OGA_FILES + "wind1.wav"],
                  checked="2026-12-01"),
    "dark-ambiences": dict(page=OGA + "dark-ambiences", title="Dark Ambiences", author="Ogrebane",
                           get=[OGA_FILES + "dark_ambiences.zip"], checked="2026-12-01"),
    "birds": dict(page=OGA + "ambient-bird-sounds", title="Ambient Bird Sounds", author="isaiah658",
                  get=[OGA_FILES + "birds-isaiah658_0.ogg"], checked="2026-12-01"),
    "crickets": dict(page=OGA + "crickets-ambient-noise-loopable", title="Crickets Ambient Noise - loopable",
                     author="Wolfgang_", get=[OGA_FILES + "crickets_1.mp3"], checked="2026-12-01"),
    "wind-whoosh": dict(page=OGA + "wind-whoosh-loop", title="wind whoosh loop", author="SketchMan3",
                        get=[OGA_FILES + "wind%20woosh%20loop.ogg"], checked="2026-12-01"),
    "rustles": dict(page=OGA + "20-rustles-dry-leaves", title="20 Rustles of dry leaves", author="qubodup",
                    get=[OGA_FILES + "qubodup-rustle.7z"], checked="2026-12-01"),
    "dripping": dict(page=OGA + "dripping-water-loop", title="Dripping water loop", author="Independent.nu",
                     get=[OGA_FILES + "atmosbasement.mp3_.flac"], checked="2026-12-01"),
    "swamp": dict(page=OGA + "swamp-environment-audio", title="Swamp Environment Audio", author="LokiF",
                  get=[OGA_FILES + "swamp.ogg"], checked="2026-12-01"),
    "boiler": dict(page=OGA + "steam-boiler-sound-loop", title="Steam boiler sound loop", author="bart",
                   get=[OGA_FILES + "generator_loop.wav"], checked="2026-12-01", note="Attribution appreciated. :)"),
    "mechanical": dict(page=OGA + "mechanical-sounds", title="Mechanical Sounds", author="BMacZero",
                       get=[OGA_FILES + f"{n}.wav" for n in ("clank1", "lightclunk1", "lightclunk2", "rattle1")],
                       checked="2026-12-01"),
    "rumble": dict(page=OGA + "rumble-fx", title="rumble fx", author="cinameng", get=[OGA_FILES + "rumble.wav"],
                   checked="2026-12-01"),
    "fireplace": dict(page=OGA + "fireplace-sound-loop", title="Fireplace Sound loop", author="PagDev",
                      get=[OGA_FILES + "fire.wav"], checked="2026-12-01"),
    # 울림이 머무는 곳(0385): 낮은 웅웅임의 바탕 — 끊김 없는 고리(두 파일 가운데 둘째, 첫째는 들고 나는 꼴).
    "dark-cavern": dict(page=OGA + "dark-cavern-ambient", title="Dark Cavern Ambient", author="Paul Wortmann",
                        get=[OGA_FILES + "dark_cavern_ambient_002.ogg"], checked="2026-12-14"),
    # 빈 자리(0388 8절 · 9절 6): 팽팽한 실이 바람에 우는 높은 떨림 — 바람에 섞인 뜻 모를 높은 음(300Hz 위의 몫 0.9, 520Hz 언저리) ·
    # 귀신 울음 같은 찬 바람(10 ~ 30초에 800 ~ 2000Hz의 우는 소리).
    "windy-ambience": dict(page=OGA + "windy-ambient-noise", title="windy ambient noise", author="Some Weirdo",
                           get=[OGA_FILES + "windy_ambiance_0.ogg"], checked="2026-12-16"),
    "cold-wind": dict(page=OGA + "a-cold-wind", title="A Cold Wind", author="Umplix",
                      get=[OGA_FILES + "a_cold_wind.wav"], checked="2026-12-16",
                      note="You can credit me by my username, but credit is not necessary."),
    "fire-crackling": dict(page=OGA + "fire-crackling", title="Fire Crackling", author="AntumDeluge",
                           get=[OGA_FILES + "fire-1.wav"], checked="2026-12-01"),
    # ---- 둘째 듣기(0303 — 사장 2026-12-02)에서 "좋다"를 받아 실은 것. 받는 곳이 넓어졌다(KB reference/assets/free-game-audio-sources.md):
    # OpenGameArt(CC0 · CC BY) · Internet Archive의 USC 효과음 묶음(CC0, 항목의 licenseurl) · BigSoundBank(CC0, 소리 페이지의 License 줄 —
    # 받는 것은 페이지 재생기의 OGG: WAV는 봇 막이 폼 뒤라 받지 않는다) · Incompetech(CC BY 4.0, FAQ의 크레딧 형식).
    # `site`가 없으면 OpenGameArt. `licence`가 없으면 CC0. CC BY는 `credit`(작가가 정한 문구 그대로 — 없으면 CC BY의 기본 꼴)이 크레딧 화면
    # (i18n `set_credits_d`)과 `assets/LICENSES.md`에 같은 글로 든다(시험 `every_cc_by_credit_is_in_the_credits_and_the_licence_table`).
    "regret": dict(page=OGA + "regret-short-emotional-piano", title="Regret - Short Emotional Piano", author="Wolfgang_",
                   get=[OGA_FILES + "piano_nostalgia.wav"], checked="2026-12-04"),
    "greta": dict(site="incompetech", page="https://incompetech.com/music/royalty-free/faq.html", title="Greta Sting",
                  author="Kevin MacLeod",
                  get=["https://incompetech.com/music/royalty-free/mp3-royaltyfree/Greta%20Sting.mp3"],
                  licence="CC BY 4.0", checked="2026-12-04",
                  credit="Greta Sting Kevin MacLeod (incompetech.com) / Licensed under Creative Commons: By Attribution 4.0 / "
                         "https://creativecommons.org/licenses/by/4.0/ (shortened, faded, loudness matched)"),
    "usc-arrows": dict(site="archive", page="https://archive.org/details/SSE_Library_WEAPONS",
                       title="SSE Library — WEAPONS(ARROW)", author="USC Optical Sound Effects Library(Craig Smith)",
                       get=[ARCHIVE + "SSE_Library_WEAPONS/ARROW/WEAPArro_Five arrows whoosh by_CS_USC.flac",
                            ARCHIVE + "SSE_Library_WEAPONS/ARROW/WEAPArro_Hard arrow thud into wooden po_CS_USC.flac"],
                       checked="2026-12-04"),
    "usc-swords": dict(site="archive", page="https://archive.org/details/Red_Library_Weapons_Swords",
                       title="Red Library — Weapons, Swords", author="USC Optical Sound Effects Library(Craig Smith)",
                       get=[ARCHIVE + "Red_Library_Weapons_Swords/R26-30-Sword Stabs or Scrapes.flac",
                            ARCHIVE + "Red_Library_Weapons_Swords/R27-03-Large Sword Rings.flac"],
                       checked="2026-12-04"),
    "usc-bells": dict(site="archive", page="https://archive.org/details/Red_Library_Bells_Horns_Whistles",
                      title="Red Library — Bells, Horns, Whistles", author="USC Optical Sound Effects Library(Craig Smith)",
                      get=[ARCHIVE + "Red_Library_Bells_Horns_Whistles/R04-42-Deep Bell.flac",
                           ARCHIVE + "Red_Library_Bells_Horns_Whistles/R04-59-Short Bell Tolls.flac"],
                      checked="2026-12-04"),
    "usc-dirt": dict(site="archive", page="https://archive.org/details/SSE_Library_DIRT_SAND",
                     title="SSE Library — DIRT, SAND(MOVEMENT)", author="USC Optical Sound Effects Library(Craig Smith)",
                     get=[ARCHIVE + "SSE_Library_DIRT_SAND/MOVEMENT/DIRTMvmt_Falling rock & dirt debris_CS_USC.flac"],
                     checked="2026-12-04"),
    "usc-carts": dict(site="archive", page="https://archive.org/details/Red_Library_Carts",
                      title="Red Library — Carts", author="USC Optical Sound Effects Library(Craig Smith)",
                      get=[ARCHIVE + "Red_Library_Carts/R29-10-Large Cart or Ore Car Roll By.flac",
                           ARCHIVE + "Red_Library_Carts/R29-14-Empty Metal Cart Rumbles By.flac",
                           ARCHIVE + "Red_Library_Carts/R20-26-Metal Freight Cart.flac"],
                      checked="2026-12-04"),
    "bsb-sword": dict(site="bigsoundbank", page=BSB + "sword-that-cuts-s0127.html", title="Sword that cuts",
                      author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/0127.ogg"], checked="2026-12-04"),
    "bsb-chimes": dict(site="bigsoundbank", page=BSB + "chimes-dream-1-s2079.html", title="Chimes 'Dream' 1",
                       author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/2079.ogg"], checked="2026-12-04"),
    "bsb-ice": dict(site="bigsoundbank", page=BSB + "cracking-ice-1-s2205.html", title="Cracking ice 1",
                    author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/2205.ogg"], checked="2026-12-04"),
    "bsb-church": dict(site="bigsoundbank", page=BSB + "church-bell-s0135.html", title="Church bell",
                       author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/0135.ogg"], checked="2026-12-04"),
    "bsb-bell": dict(site="bigsoundbank", page=BSB + "bell-1-o-clock-s3446.html", title="Bell (1 o'clock)",
                     author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/3446.ogg"], checked="2026-12-04"),
    "melee3": dict(page=OGA + "3-melee-sounds", title="3 Melee sounds", author="remaxim",
                   get=[OGA_FILES + "melee%20sounds.zip"], checked="2026-12-04"),
    "machete": dict(page=OGA + "machete-vs-spatula", title="Machete vs. Spatula", author="CYBERDEViL",
                    get=[OGA_FILES + "machete_vs_spatula_4.wav"], checked="2026-12-04"),
    "healing": dict(page=OGA + "magic-words-healing-sound-effect", title="Magic Words + Healing Sound Effect",
                    author="Spring Spring", get=[OGA_FILES + "health_restore.wav"], checked="2026-12-04",
                    note="Produced by Julie Damsgaard/Spring Spring/Spring Enterprises @ https://spring-enterprises.neocities.org"),
    "ice-spells": dict(page=OGA + "ice-spells", title="Ice spells", author="bart", get=[OGA_FILES + "icespells.zip"],
                       checked="2026-12-04"),
    "glass": dict(page=OGA + "glass-break", title="Glass Break", author="Till Behrend",
                  get=[OGA_FILES + "glass_breaking.wav"], checked="2026-12-04"),
    "crunch": dict(page=OGA + "5-break-crunch-impacts", title="5 break, crunch impacts", author="Independent.nu",
                   get=[OGA_FILES + "independent_nu_ljudbank-break_crunch_impact.7z"], checked="2026-12-04"),
    "splatter": dict(page=OGA + "2-wooden-squish-splatter-sequences", title="2 wooden squish splatter sequences",
                     author="Independent.nu", get=[OGA_FILES + "independent_nu_ljudbank-extreme_splatter.7z"],
                     checked="2026-12-04"),
    # 페이지의 Copyright/Attribution Notice: "If you use the effects, it would be great to give me a credit." + 아래 따옴표 안의 글.
    "virix": dict(page=OGA + "magic-sfx-sample", title="Magic SFX Sample", author="ViRiX",
                  get=[OGA_FILES + "Magic%20SFX%20Preview%20Pack.zip"], licence="CC BY 3.0", checked="2026-12-04",
                  credit="Some of the sounds in this project were created by ViRiX Dreamcore (David Mckee) "
                         "www.soundcloud.com/virix - \"Magic SFX Sample\", CC BY 3.0, "
                         "https://opengameart.org/content/magic-sfx-sample (trimmed, loudness matched)"),
    "leohpaz": dict(page=OGA + "8-magic-attacks", title="8 Magic Attacks", author="leohpaz",
                    get=[OGA_FILES + f for f in ("25_wind_01.ogg", "30_earth_02.ogg", "45_charge_05.ogg")],
                    licence="CC BY 4.0", checked="2026-12-04",
                    credit="\"8 Magic Attacks\" by leohpaz, CC BY 4.0, https://opengameart.org/content/8-magic-attacks "
                           "(trimmed, loudness matched)"),
    "smite": dict(page=OGA + "magic-smite", title="Magic Smite", author="spookymodem",
                  get=[OGA_FILES + "Magic%20Smite.wav"], licence="CC BY 3.0", checked="2026-12-04",
                  credit="\"Magic Smite\" by spookymodem, CC BY 3.0, https://opengameart.org/content/magic-smite "
                         "(trimmed, loudness matched)"),
    # ---- 화로 곡 넷을 돌려 튼다(0304 — 사장 2026-12-04 "화로곡은 넷 중에 랜덤 하던 순차적으로 틀던 하자"): 0303의 대안 셋을 싣는다.
    # 묶음의 세 곡 가운데 둘째 듣기에서 들려 드린 것은 첫 곡 "A Warm Fireplace"(페이지에 크레딧 문구가 따로 없다 — CC BY의 기본 꼴).
    "snowy": dict(page=OGA + "snowy-cozyness-calm-pianoguitar", title="Snowy Cozyness (Calm Piano/Guitar)",
                  author="MouthlessGames", get=[OGA_FILES + "A%20Warm%20Fireplace_0.ogg"], licence="CC BY 3.0",
                  checked="2026-12-04",
                  credit="\"A Warm Fireplace\" from \"Snowy Cozyness (Calm Piano/Guitar)\" by MouthlessGames, CC BY 3.0, "
                         "https://opengameart.org/content/snowy-cozyness-calm-pianoguitar (cut to a loop, loudness matched)"),
    # 작가의 댓글(2016-12-24): "You can either credit me with my user name here, "VWolfdog" or by the name "Jordy Hake"."
    "harp": dict(page=OGA + "soft-mysterious-harp-loop", title="Soft Mysterious Harp Loop", author="VWolfdog",
                 get=[OGA_FILES + "Harp.ogg"], licence="CC BY 3.0", checked="2026-12-04",
                 credit="\"Soft Mysterious Harp Loop\" by VWolfdog, CC BY 3.0, "
                        "https://opengameart.org/content/soft-mysterious-harp-loop (loudness matched)"),
    # 페이지의 "Attribution format:" 그대로 + 바꾼 것(CC BY 4.0은 바꾼 것을 밝힌다 — 0303의 꼴).
    "midvinter": dict(site="scottbuckley", page="https://www.scottbuckley.com.au/library/midvinter/", title="Midvinter",
                      author="Scott Buckley",
                      get=["https://www.scottbuckley.com.au/library/wp-content/uploads/2021/12/Midvinter.mp3"],
                      licence="CC BY 4.0", checked="2026-12-04",
                      credit="'Midvinter' by Scott Buckley - released under CC-BY 4.0. www.scottbuckley.com.au "
                             "(first passage cut to a loop, loudness matched)"),
    # ---- 보스전 곡(0406 — 명진 2026-12-29 "추천 곡으로 넣기").
    # 페이지의 둘째 파일(REUPLOAD — "newer version … better timing and quality")을 쓴다.
    "lament": dict(page=OGA + "fantasy-lament-for-a-warriors-soul", title="Fantasy: Lament for a Warrior's Soul",
                   author="RandomMind", get=[OGA_FILES + "Lament_for_a_Warriors_Soul_REUPLOAD.mp3"], checked="2026-12-29"),
    # 페이지의 표기 안내는 작가의 누리집(matthewpablo.com/services)을 가리킨다 — 게임에는 "Music by Matthew Pablo / www.matthewpablo.com".
    # 그 누리집의 "쓰기 전에 연락하라"는 그 누리집에서 받은 곡의 말이고, 이 파일은 작가가 OpenGameArt에 CC BY 3.0으로 올린 것이다.
    "colossal": dict(page=OGA + "colossal-boss-battle-theme", title="Colossal Boss Battle Theme", author="Matthew Pablo",
                     get=[OGA_FILES + "Colossal%20Boss%20Battle%20Theme_0.zip"], licence="CC BY 3.0", checked="2026-12-29",
                     credit="\"Colossal Boss Battle Theme\" - Music by Matthew Pablo, www.matthewpablo.com, CC BY 3.0, "
                            "https://opengameart.org/content/colossal-boss-battle-theme (loudness matched, one choir shout cut out)"),
    "percussion": dict(page=OGA + "cinematic-percussion-loop", title="Cinematic percussion loop", author="Marwan Antonios",
                       get=[OGA_FILES + "Cinematic%20percussion%20loop%202.wav"], checked="2026-12-29"),
    # ---- 첫 듣기(0296 — 사장 2026-12-01)에서 "좋다"를 받고도 짓지 않았던 것(0317): 뭉툭한 맞힘 · 휘두름 · 불 · 흡수.
    # S1-8 Kenney impact-sounds는 받는 주소가 그때마다 서명된다(0296 6절) — 이 표로 다시 받을 수 없어 싣지 않는다.
    "hits-punches": dict(page=OGA + "37-hitspunches", title="37 hits/punches", author="Independent.nu",
                         get=[OGA_FILES + "independent_nu_ljudbank-hits_and_punches.7z"], checked="2026-12-07"),
    "impact-blocks": dict(page=OGA + "10-impactshield-blocks", title="10 Impact/Shield Blocks", author="StarNinjas",
                          get=[OGA_FILES + "impact_-_starninjas.zip"], checked="2026-12-07"),
    "swishes": dict(page=OGA + "swishes-sound-pack", title="Swishes Sound Pack", author="artisticdude",
                    get=[OGA_FILES + "swishes.zip"], checked="2026-12-07"),
    "catching-fire": dict(page=OGA + "catching-fire", title="Catching fire", author="themightyglider",
                          get=[OGA_FILES + "flame_0.ogg"], checked="2026-12-07"),
    "flare-ignition": dict(page=OGA + "flare-ignition", title="Flare ignition", author="qubodup",
                           get=[OGA_FILES + "ignition.flac"], checked="2026-12-07"),
    "energy-drain": dict(page=OGA + "energy-drain", title="Energy Drain", author="qubodup",
                         get=[OGA_FILES + "qubodup-PowerDrain.7z"], checked="2026-12-07"),
    # ---- 셋째 듣기(0318 — 사장 2026-12-07)에서 "좋다"를 받아 실은 것. 박자의 종 · 땅울림 · 돌진 예고를 빌려 쓰던 자리와 회복 · 얼음 ·
    # 종지기의 종. 모두 CC0(CC BY 4.0인 JC Sounds 둘은 같은 자리를 CC0가 채워 싣지 않았다 — R2-1). R3-I-1 Spell sounds는 "좋다"였지만
    # 페이지의 라이선스 칸이 OGA-BY 3.0 · CC0 둘이라(여러 라이선스 — 0296 8절) 싣지 않는다.
    "bsb-sword-slide": dict(site="bigsoundbank", page=BSB + "sword-s0129.html", title="Sword",
                            author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/0129.ogg"], checked="2026-12-07"),
    "metal-impact": dict(page=OGA + "metal-impact-sounds", title="Metal Impact Sounds", author="BMacZero",
                         get=[OGA_FILES + "bing1.wav", OGA_FILES + "clink2.wav"], checked="2026-12-07"),
    "bsb-boomerang": dict(site="bigsoundbank", page=BSB + "boomerang-or-stick-passage-s2032.html",
                          title="Boomerang or stick, passage", author="Joseph SARDIN(BigSoundBank)",
                          get=[BSB + "UPLOAD/ogg/2032.ogg"], checked="2026-12-07"),
    "usc-foley4": dict(site="archive", page="https://archive.org/details/Red_Library_Foley_Props_4",
                       title="Red Library — Foley, Props 4", author="USC Optical Sound Effects Library(Craig Smith)",
                       get=[ARCHIVE + "Red_Library_Foley_Props_4/R27-05-Foley Hits - Leather Wood Metal.flac"],
                       checked="2026-12-07"),
    "metal-clangs": dict(page=OGA + "metal-clang-sounds", title="Metal clang sounds", author="bart",
                         get=[OGA_FILES + "clangs.zip"], checked="2026-12-07"),
    "usc-bullets": dict(site="archive", page="https://archive.org/details/SSE_Library_BULLETS",
                        title="SSE Library — BULLETS(RICOCHET)", author="USC Optical Sound Effects Library(Craig Smith)",
                        get=[ARCHIVE + "SSE_Library_BULLETS/RICOCHET/BLLTRico_Rifle ricochets_CS_USC.flac"],
                        checked="2026-12-07"),
    "bsb-bowl": dict(site="bigsoundbank", page=BSB + "tibetan-bowl-singing-s1109.html", title="Tibetan bowl singing",
                     author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/1109.ogg"], checked="2026-12-07"),
    "bsb-gong": dict(site="bigsoundbank", page=BSB + "gong-sweet-s1482.html", title="Gong, sweet",
                     author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/1482.ogg"], checked="2026-12-07"),
    "usc-scifi": dict(site="archive", page="https://archive.org/details/Red_Library_Sci-Fi",
                      title="Red Library — Sci-Fi", author="USC Optical Sound Effects Library(Craig Smith)",
                      get=[ARCHIVE + "Red_Library_Sci-Fi/R19-15-Fantasy Tones with Reverb.flac",
                           ARCHIVE + "Red_Library_Sci-Fi/R04-56-Synthesized Wave.flac",
                           ARCHIVE + "Red_Library_Sci-Fi/R20-48-Noise Slows to Full Stop.flac"],
                      checked="2026-12-07"),
    "usc-voices": dict(site="archive", page="https://archive.org/details/Red_Library_Voices_Men_1",
                       title="Red Library — Voices, Men 1", author="USC Optical Sound Effects Library(Craig Smith)",
                       get=[ARCHIVE + "Red_Library_Voices_Men_1/R21-27-Man Whispers.flac",
                            ARCHIVE + "Red_Library_Voices_Men_1/R15-52-Man Breathing In and Out.flac"],
                       checked="2026-12-07"),
    "usc-redmetal": dict(site="archive", page="https://archive.org/details/Red_Library_Metal",
                         title="Red Library — Metal", author="USC Optical Sound Effects Library(Craig Smith)",
                         get=[ARCHIVE + "Red_Library_Metal/R16-33-Chains Dragging.flac"], checked="2026-12-07"),
    "usc-metal": dict(site="archive", page="https://archive.org/details/SSE_Library_METAL",
                      title="SSE Library — METAL(CRASH & DEBRIS)", author="USC Optical Sound Effects Library(Craig Smith)",
                      get=[ARCHIVE + "SSE_Library_METAL/CRASH & DEBRIS/METLCrsh_Large hard metal crash; optical_CS_USC.flac"],
                      checked="2026-12-07"),
    "usc-magic": dict(site="archive", page="https://archive.org/details/SSE_Library_MAGIC",
                      title="SSE Library — MAGIC(ELEMENTAL)", author="USC Optical Sound Effects Library(Craig Smith)",
                      get=[ARCHIVE + "SSE_Library_MAGIC/ELEMENTAL/MAGElem_Spooky eerie ghost wind; synthesized tape_CS_USC.flac"],
                      checked="2026-12-07"),
    "teleport": dict(page=OGA + "teleport-spell", title="Teleport Spell", author="Ogrebane",
                     get=[OGA_FILES + "teleport.wav"], checked="2026-12-07"),
    "usc-trains": dict(site="archive", page="https://archive.org/details/SSE_Library_TRAINS",
                       title="SSE Library — TRAINS(CLACK · BRAKE)", author="USC Optical Sound Effects Library(Craig Smith)",
                       get=[ARCHIVE + "SSE_Library_TRAINS/CLACK/TRNClak_Train wheels clicking ; isolated sweetener_CS_USC.flac",
                            ARCHIVE + "SSE_Library_TRAINS/BRAKE/TRNBrake_Train wheels stopping hard; rusty squeaks_CS_USC.flac"],
                       checked="2026-12-07"),
    "usc-redtrains": dict(site="archive", page="https://archive.org/details/Red_Library_Trains",
                          title="Red Library — Trains", author="USC Optical Sound Effects Library(Craig Smith)",
                          get=[ARCHIVE + "Red_Library_Trains/R20-46-Train Wheels Clicking on Tracks.flac"],
                          checked="2026-12-07"),
    "bsb-freight": dict(site="bigsoundbank", page=BSB + "freight-train-crossing-s3341.html", title="Freight train crossing",
                        author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/3341.ogg"], checked="2026-12-07"),
    "bsb-sparkling": dict(site="bigsoundbank", page=BSB + "sparkling-water-s0230.html", title="Sparkling water",
                          author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/0230.ogg"], checked="2026-12-07"),
    "bsb-brooklet": dict(site="bigsoundbank", page=BSB + "brooklet-s0864.html", title="Brooklet",
                         author="Joseph SARDIN(BigSoundBank)", get=[BSB + "UPLOAD/ogg/0864.ogg"], checked="2026-12-22"),
    "usc-ceramics": dict(site="archive", page="https://archive.org/details/SSE_Library_CERAMICS",
                         title="SSE Library — CERAMICS(CRASH & DEBRIS)", author="USC Optical Sound Effects Library(Craig Smith)",
                         get=[ARCHIVE + "SSE_Library_CERAMICS/CRASH & DEBRIS/CERMCrsh_Pottery fall and breaks; several takes_CS_USC.flac"],
                         checked="2026-12-07"),
    "usc-glass": dict(site="archive", page="https://archive.org/details/SSE_Library_GLASS",
                      title="SSE Library — GLASS(CRASH & DEBRIS)", author="USC Optical Sound Effects Library(Craig Smith)",
                      get=[ARCHIVE + "SSE_Library_GLASS/CRASH & DEBRIS/GLASCrsh_Large pane of glass breaks; dull; sweetener_CS_USC.flac"],
                      checked="2026-12-07"),
    "bsb-frozen-grass": dict(site="bigsoundbank", page=BSB + "steps-in-the-frozen-grass-s0882.html",
                             title="Steps in the frozen grass", author="Joseph SARDIN(BigSoundBank)",
                             get=[BSB + "UPLOAD/ogg/0882.ogg"], checked="2026-12-07"),
    "usc-bellcreak": dict(site="archive", page="https://archive.org/details/Red_Library_Bells_Horns_Whistles",
                          title="Red Library — Bells, Horns, Whistles", author="USC Optical Sound Effects Library(Craig Smith)",
                          get=[ARCHIVE + "Red_Library_Bells_Horns_Whistles/R05-01-Metal Bell with Creaking.flac"],
                          checked="2026-12-07"),
    # ---- 0319: 첫 듣기(0296)의 "좋다" 가운데 남은 것 — 발소리 · 착지(S3) · 적(S4) · 세계의 물건(S5) · UI(S6). 모두 OpenGameArt의 CC0 하나뿐.
    # Kenney impact-sounds(S3-5)는 kenney.nl만 있고(서명한 주소 — 0296) OpenGameArt에 같은 묶음이 없어 뺐다. Kenney rpg-audio(S5-6)는
    # Kenney가 OpenGameArt에 올린 같은 묶음 "50 RPG sound effects"(S3-3)로 받는다. minecart.wav(S5-7)는 freesound라 뺐다(지시).
    # 받아 봤지만 숫자로 빠져 표에서 뺀 것(0319 "뺀 것"): Moving Boulder(S5-3) · 10 Clicks and Switches(S5-4) · 80 CC0 creature SFX #1(S4-2).
    "tw-steps": dict(page=OGA + "different-steps-on-wood-stone-leaves-gravel-and-mud",
                     title="Different steps on wood, stone, leaves, gravel and mud", author="TinyWorlds",
                     get=[OGA_FILES + "%5Bkdd%5DDifferentSteps_0.zip"], checked="2026-12-07"),
    "fantozzi-steps": dict(page=OGA + "fantozzis-footsteps-grasssand-stone", title="Fantozzi's Footsteps (Grass/Sand & Stone)",
                           author="Fantozzi", get=[OGA_FILES + "Fantozzi-footsteps.7z"], checked="2026-12-07"),
    "rpg50": dict(page=OGA + "50-rpg-sound-effects", title="50 RPG sound effects", author="Kenney",
                  get=[OGA_FILES + "RPGsounds_Kenney.zip"], checked="2026-12-07",
                  note='Credit "Kenney.nl" or "www.kenney.nl", this is not mandatory.'),
    "jump-land": dict(page=OGA + "jump-landing-sound", title="Jump Landing Sound", author="MentalSanityOff",
                      get=[OGA_FILES + "jumpland.wav"], checked="2026-12-07"),
    "wood-cracks": dict(page=OGA + "35-wooden-crackshitsdestructions", title="35 wooden cracks/hits/destructions",
                        author="Independent.nu", get=[OGA_FILES + "independent_nu_ljudbank-wood_crack_hit_destruction.7z"],
                        checked="2026-12-07"),
    "rd-creature2": dict(page=OGA + "80-cc0-creture-sfx-2", title="80 CC0 creture SFX #2", author="rubberduck",
                         get=[OGA_FILES + "80-CC0-creature-sfx-2.zip"], checked="2026-12-07"),
    "ogre-monster": dict(page=OGA + "monster-sound-pack-volume-1", title="Monster Sound Pack, Volume 1", author="Ogrebane",
                         get=[OGA_FILES + "monster-sounds-volume-2.zip"], checked="2026-12-07"),
    "deep-roar": dict(page=OGA + "cc0-deep-monster-roar", title="CC0 Deep Monster Roar", author="trazzz123",
                      get=[OGA_FILES + "monster_roar.wav"], checked="2026-12-07"),
    "stone-door": dict(page=OGA + "stone-door", title="Stone Door", author="bonebrah", get=[OGA_FILES + "stone_door.ogg"],
                       checked="2026-12-07"),
    "rd-metalwood": dict(page=OGA + "100-cc0-metal-and-wood-sfx", title="100 CC0 metal and wood SFX", author="rubberduck",
                         get=[OGA_FILES + "100-CC0-wood-metal-SFX.zip"], checked="2026-12-07"),
    "chimey": dict(page=OGA + "chimey-ui-sounds", title="Chimey UI Sounds", author="MouseBYTE",
                   get=[OGA_FILES + "mousebyte_chimeyui.7z"], checked="2026-12-07"),
    "joth-ui": dict(page=OGA + "7-assorted-sound-effects-menu-level-up", title="7 Assorted Sound Effects (Menu, Level Up)",
                    author="Joth", get=[OGA_FILES + "UISoundEffects.zip"], checked="2026-12-07"),
    "lamb-ui": dict(page=OGA + "ui-sound-effects-button-clicks-user-feedback-notifications",
                    title="UI Sound Effects (Button Clicks, User Feedback, Notifications)", author="Robin Lamb",
                    get=[OGA_FILES + "ui_ogg.zip"], checked="2026-12-07"),
}

# 곡: (게임 이름, 출처, 파일, 고리). 고리는
#   True  — 고리로 지은 파일 그대로.
#   False — 고리가 아닌 곡(`Battle.mp3` — 끝이 2.4초 비어 있다): 앞뒤의 빈 곳을 자르고 이어 돌린다(첫머리가 조용한 도입이라 끝 화음 → 도입).
#   ("xfade", 시작 초, 길이 초, 교차 초) — 긴 곡의 한 구간을 고리로(`loop_of` — 끝 뒤의 교차 초를 처음에 같은 힘으로 겹친다).
#     길이는 곡 안에서 그대로 되풀이되는 마디의 길이로 잰다(같은 표본이면 이음매가 없다).
#   ("as", 파일) — 고리로 지은 파일 그대로, 크기는 그 파일을 재서 맞춘다(같이 도는 두 판을 같은 배로).
#   ("phrase", 시작 초, 끝 초, 놓는 초) — 악구 하나를 잘라 이어 돌린다: 시작 = 첫 음의 어택 바로 앞, 끝 = 다음 악구의 어택 바로 앞,
#     끝의 울림은 `놓는 초`에 내린다(박자가 그대로 이어진다 — 다음 악구 대신 같은 악구의 첫 음이 제 박에 온다).
# 자리마다의 곡은 `src/music.rs`: title = 타이틀, gate_one = 문지기 1단계, gate_two = 2단계(앞쪽 넷), deep_* = 뒤쪽 넷, last_fight = 마지막 싸움, field_fight = 필드 보스, hearth_* = 화로(`music::Hearth` — 넷을 돌린다).
# 화로 곡은 화로 창 동안 통째로 풀린다(스테레오 f32 — 1초 ≈ 0.35MB) — 그래서 90초를 넘지 않게 자른다(0304).
COLOSSUS = "x/Colossal Boss Battle Theme/Blackmoor Colossus Loop"
MUSIC = [
    ("title", "cathedral", "forest_2_0.ogg", True),
    ("gate_one", "battle-theme", "Battle.mp3", False),
    ("gate_two", "jrpg-evil", "x/Evil1 - Ancient Evil Awakens.ogg", True),
    # 화로(0303 — 둘째 듣기 R2-H-6): 49초 피아노, 끝이 잦아들어 빈 곳을 자르고 이어 돌린다(끝 → 첫 화음).
    ("hearth_regret", "regret", "piano_nostalgia.wav", False),
    # 화로(0304 — R2-H-1): 80.4초 파일은 0.1초 빈 곳 + 13.1초 마디의 되풀이 — 2.0초부터 52.338초 동안이 그 뒤에 표본까지 같게
    # 되풀이된다(54.338초부터 · 2 ~ 16초 어디서 재도 상관 1.000). 그래서 4초부터 52.3378초를 고리로(교차 0.5초 — 같은 표본끼리).
    ("hearth_snow", "snowy", "A Warm Fireplace_0.ogg", ("xfade", 4.0, 52.3378, 0.5)),
    # 화로(0304 — R2-H-4): 54.9초 하프 고리(페이지의 "Loop" — 끝이 0으로 잦아들지 않는다). 아주 작게 섞여 있다(봉우리 −20dBFS).
    ("hearth_harp", "harp", "Harp.ogg", True),
    # 화로(0304 — R2-H-8): 4분 34초 — 통째로 풀면 97MB다. 첫 악구(피아노의 자장가 한 번 — 1.58초의 첫 어택부터 59.52초에 둘째 악구가
    # 크게 들어서기 바로 앞까지, 57.94초)만 잘라 돌린다. 끝 0.25초는 앞 박의 울림을 내린다(둘째 악구의 어택은 넣지 않는다).
    ("hearth_midvinter", "midvinter", "Midvinter.mp3", ("phrase", 1.56, 59.50, 0.25)),
    # 뒤쪽 문지기 넷(0406): 같은 고리(117.6초)의 합창 없는 판 · 있는 판. 둘은 같이 돌다가 합창만 얹히므로(`music::Slot::mate`) 크기도 같은
    # 배로 맞춘다 — 저마다 맞추면 합창이 든 판의 악기가 작아져 바뀌는 순간 반주가 꺼진다. 재는 것은 합창이 든 쪽.
    ("deep_one", "colossal", COLOSSUS + " (No Vocals).wav", ("as", COLOSSUS + ".wav")),
    ("deep_two", "colossal", COLOSSUS + ".wav", ("as", COLOSSUS + ".wav")),
    # 마지막 싸움(0406): 163초 가운데 118초까지가 본문이고 그 뒤는 45초 동안 −30dB의 맺음이다 — 고리로 돌면 싸움이 한참 조용해진다.
    # 첫 음(1.44초) 바로 앞부터 마지막 화음이 다 울린 121.6초까지만 돌린다. 한 숨 쉬고 처음으로.
    ("last_fight", "lament", "Lament_for_a_Warriors_Soul_REUPLOAD.mp3", ("phrase", 1.40, 121.60, 0.6)),
    # 필드 보스(0406): 12초 북 고리 그대로.
    ("field_fight", "percussion", "Cinematic percussion loop 2.wav", True),
]
# 사장이 "좋다"고 했지만 이번에 싣지 않은 것(바꿔 끼울 때 위 표의 한 줄 — 0296 "남겨 둔 것"). 받지도 만들지도 않는다.
ALTERNATES = [
    ("title", OGA + "at-the-end-of-hope", "at_the_end_of_hope_loop.wav", "Emma_MA — 72초 고리"),
    ("gate_*", OGA + "jrpg-pack-3-evil", "Evil2 - Catacombs.ogg · Evil5 - Whispers From Beyond.ogg",
     "같은 묶음 — 300Hz 위 0.08 · 0.07(폰에서 약함)"),
    ("amb_workings", "https://kenney.nl/assets/impact-sounds", "impactMining_000.ogg · impactMining_002.ogg",
     "Kenney 곡괭이 소리 — 받기 단추가 서명한 주소를 내줘 표로 다시 받을 수 없다(손으로 받아 줄 때)"),
    # 0303 — 둘째 듣기에서 "좋다"였지만 싣지 않은 것(까닭은 0303 표). 화로의 셋(R2-H-1 · 4 · 8)은 0304에서 `MUSIC`으로 옮겼다.
    ("gate_two", "https://www.scottbuckley.com.au/library/goliath/", "R2-M7-3 Goliath(Scott Buckley)", "문지기 곡은 0296 그대로(R2-2)"),
    ("gate_two", "https://incompetech.com/music/royalty-free/music.html", "R2-M7-4 Clash Defiant(Kevin MacLeod)", "문지기 곡은 0296 그대로(R2-2)"),
    ("sting_won", OGA + "levelup-sound-atmospheric", "R2-M10-1 LevelUp Sound Atmospheric", "CC-BY — Greta Sting 하나로"),
    ("arrow", OGA + "crossbow-shot", "R2-S1a-1 Crossbow Shot", "CC-BY — CC0(USC 화살)가 먼저(R2-1)"),
    ("blade_hit", "https://archive.org/details/Red_Library_Weapons_Swords", "R2-S1b-5 R27-03-Large Sword Rings",
     "울리는 날은 패링 · 튕김처럼 '막힌' 소리로 읽혔다(0284 p-dagger) — 맞힘에 싣지 않았다"),
    ("magic", OGA + "magic-sfx-sample", "R2-S2h-4 Magic SFX Sample — Healing Full · Fire impact 1 · Ice attack 2 · Wind effects 5",
     "CC BY 3.0 — 회복 · 얼음은 CC0 후보가 먼저(R2-1), 불은 1차의 CC0 후보가 기다린다"),
    ("ice", OGA + "ice-electricity-magic", "R2-S2i-2 Ice & Electricity Magic", "얼음 칸은 CC0 셋으로 찼다"),
    ("root", OGA + "growth-spell", "R2-S2r-1 Growth Spell", "뿌리 칸은 CC0 셋으로 찼다"),
    ("knell", "https://archive.org/details/Red_Library_Bells_Horns_Whistles", "R2-S7-1 R04-42-Deep Bell",
     "13초 동안 고르지 않게 거듭 치는 녹음이라 한 번만 깨끗이 자를 곳이 없다"),
]
# 짧은 곡: (게임 이름, 출처, 파일, 가장 긴 길이 초, 끝을 줄이는 초).
STINGS = [
    ("sting_fall_0", "sad-clips", "sadending1.ogg", 14.0, 0.05),
    ("sting_fall_1", "sad-clips", "sadending2.ogg", 14.0, 0.05),
    ("sting_fall_2", "sad-clips", "sadending3.ogg", 14.0, 0.05),
    # 20.6초 가운데 소리는 앞 6초에 있다(그 뒤는 −45dB 아래의 꼬리) — 10초에서 끊고 끝 3초를 줄인다. 96kHz 원본.
    ("sting_gate_down", "dark-stinger", "dark_stinger_0.ogg", 10.0, 3.0),
    # 핵을 쥐어 아래 길이 열린다(0303 — R2-M10-6, CC BY 4.0): 18초 가운데 소리는 14초까지 — 15초에서 끊고 끝 1.5초를 줄인다.
    ("sting_won", "greta", "Greta Sting.mp3", 15.0, 1.5),
    # 뒤쪽 문지기의 2단계로 넘어온 순간(0406 보탬): 합창 있는 판에서 없는 판을 빼면 합창만 남는다(합창이 쉬는 76 ~ 88초의 차이가
    # −127dB — 반주는 표본까지 같다). 110.6초의 외침 한 번(다 → 라)과 그 울림. 곡의 바탕이 처음부터 끝까지 라라 어느 때에 겹쳐도 음이
    # 부딪히지 않고, 앞뒤가 −50dB 아래라 깨끗하게 잘린다.
    ("sting_choir", "colossal", ("minus", COLOSSUS + ".wav", COLOSSUS + " (No Vocals).wav", 110.50, 112.70), 2.2, 0.5),
]

# 환경음: 이름 → 바탕 겹들(`bed`) + 흩는 조각들(`at`). 고리의 길이는 첫 바탕이 정한다.
# bed: (출처, 파일, 시작 초 | None = 파일 전체가 고리, 되풀이 수 또는 길이 초, 교차 초, 겹의 dB)
#   - 시작이 None이면 파일 전체를 교차로 이어 `되풀이 수`번 늘어놓는다. 숫자면 그 자리부터 `길이`초를 잘라 교차로 잇는다.
#   - 일곱째 칸(없어도 된다)은 덧 dict — `bed_shape`: rate · lowpass · level.
#   - 뒤의 바탕은 첫 바탕의 길이에 맞춘다(파일이 짧으면 앞뒤를 줄여 가운데에 한 번 얹는다 — `once`).
# at: (초, 출처, 파일, 봉우리 dB — 바탕 RMS 기준)
# 환경음의 조각(`at`)의 덧: cut = (시작 초, 끝 초), rate = 빨리 돌리는 배(음이 오른다), lowpass = 높은 대역을 깎는 문턱 Hz.
BELL_FAR = {"cut": (9.98, 15.5), "rate": 2 ** (3 / 12), "lowpass": 1200.0}
# 뿌리의 안쪽(0386): 더 먼 종(온음 내림 · 700Hz 위를 깎음) · 뿌리가 조이는 낮은 삐걱임(옥타브 내려 늘임) · 먼 물방울(높은 대역을 깎음).
BELL_FARTHER = {"cut": (9.98, 15.5), "rate": 2 ** (-2 / 12), "lowpass": 700.0}
CREAK_LOW = {"rate": 0.5, "lowpass": 1400.0}
# 빈 자리(0388): 가장 가까운 종(완전4도 내림 · 높은 대역을 거의 그대로).
BELL_NEAR = {"cut": (9.98, 15.5), "rate": 2 ** (-5 / 12), "lowpass": 4000.0}
DRIP_FAR = {"lowpass": 2500.0}
# 뿌리 아래(0392): 모든 지역 가운데 가장 가깝고 가장 낮은 종(완전5도 내림 · 높은 대역을 그대로).
BELL_BELOW = {"cut": (9.98, 15.5), "rate": 2 ** (-7 / 12), "lowpass": 9000.0}
# 뿌리 아래의 낮은 울림: 싱잉볼을 두 배 느리게(한 옥타브 아래) · 사그라드는 세기를 2초 창으로 고르게 · 1.6kHz 위를 깎는다.
BOWL_HUM = {"rate": 1 / 2, "level": 2.0, "lowpass": 1600.0}
BELOW_LEN = 19.0
# 목마른 뿌리(0390): 마른 땅과 뿌리가 갈라지는 소리(낮추고 늘여 나무 티를 지운다).
USC_DIRT = "DIRTMvmt_Falling rock & dirt debris_CS_USC.flac"
CRACK_DRY = {"rate": 0.62, "lowpass": 2200.0}
AMB = {
    # 침묵의 성소(A1): 낮은 바람과 물방울의 굴(폰에서는 거의 안 들린다 — 300Hz 위 0.05) 위에, 폰에서도 들리는 합성 바람을 얇게,
    # 어두운 울림 둘을 드물게.
    "amb_sanctuary": dict(
        bed=[("dungeon-ambience", "dungeon_ambient_1_0.ogg", 28.0, 32.0, 2.0, 0.0),
             ("wind1", "wind1.wav", 6.0, 32.0, 2.0, -5.0)],
        at=[(9.4, "dark-ambiences", "x/dark_ambiences/ambience-1.wav", 8.0),
            (22.7, "dark-ambiences", "x/dark_ambiences/ambience-3.wav", 5.0)],
    ),
    # 이름 없는 숲(서막, A2): 귀뚜라미 고리 셋(11.2초 × 3) 위에 새소리를 한 번(낮게 — 해 질 녘의 숲이라 귀뚜라미가 바탕).
    "amb_forest": dict(
        bed=[("crickets", "crickets_1.mp3", None, 3, 0.25, 0.0),
             ("birds", "birds-isaiah658_0.ogg", "once", 1.4, 1.0, -5.0)],
        at=[],
    ),
    # 떠난 마을(A3): 높은 바람 고리(5.7초 × 4)를 느리게 부풀렸다 줄이고(되풀이가 들리지 않게 — 고리 길이를 주기로), 마른 잎을 흩는다.
    "amb_village": dict(
        bed=[("wind-whoosh", "wind woosh loop.ogg", None, 4, 0.25, 0.0)],
        swell=[(1, 2.5, 0.0), (2, 1.5, 1.3)],
        at=[(2.1, "rustles", "x/rustle/rustle01.flac", 9.0), (7.9, "rustles", "x/rustle/rustle03.flac", 11.0),
            (11.6, "rustles", "x/rustle/rustle02.flac", 7.0), (16.8, "rustles", "x/rustle/rustle01.flac", 6.0),
            (19.9, "rustles", "x/rustle/rustle03.flac", 9.0)],
    ),
    # 잔뿌리의 정원(A4): 물방울 고리 둘(19.8초 × 2) 위에 늪(벌레 · 보글거림 — 폰에서 약하다)의 한 구간. 물방울의 봉우리가 높아(봉우리 ÷ RMS
    # 34dB) 고리 전체는 −26 LUFS에 못 미친다 — 늪을 3dB 올려 바탕을 채운다.
    "amb_garden": dict(
        bed=[("dripping", "atmosbasement.mp3_.flac", None, 2, 0.25, 0.0),
             ("swamp", "swamp.ogg", 28.0, None, 2.0, 3.0)],
        at=[],
    ),
    # 멈추지 않는 갱도(A5): 보일러 고리 둘(21.9초 × 2) + 낮은 울림 두 번 + 쇠 부딪힘 · 덜컹거림을 고르지 않게.
    "amb_workings": dict(
        bed=[("boiler", "generator_loop.wav", None, 2, 0.25, 0.0)],
        at=[(2.6, "rumble", "rumble.wav", 6.0), (24.9, "rumble", "rumble.wav", 4.0),
            (6.4, "mechanical", "clank1.wav", 9.0), (13.9, "mechanical", "lightclunk1.wav", 6.0),
            (17.6, "mechanical", "lightclunk2.wav", 7.0), (22.7, "mechanical", "rattle1.wav", 5.0),
            (29.3, "mechanical", "lightclunk2.wav", 5.0), (33.1, "mechanical", "clank1.wav", 5.0),
            (37.8, "mechanical", "lightclunk1.wav", 7.0), (41.2, "mechanical", "rattle1.wav", 4.0)],
    ),
    # 울림이 머무는 곳(A7 — 0384 8절 · 0385): 낮은 웅웅임(동굴의 낮은 고리 한 구간 — 40 ~ 160Hz, 폰에서는 거의 안 들린다) 위에 폰에서도
    # 들리는 합성 바람을 얇게, 멀리서 한 번씩 종 두 번을 낮게(5.6초 · 24.1초 — 고리 40초, 사이를 고르지 않게). 종은 길 안내 종(`knell` —
    # 교회 종 153 · 301Hz)의 같은 한 번 치기를 단3도 올리고(182 · 358Hz — 울림판의 종 157 · 238 · 296Hz, 큰 종 252Hz와도 다르다)
    # 높은 대역을 깎아 멀게. 같은 종의 다른 음 = "치는 이 없는 둘째 종"(0384 1절). USC Deep Bell은 13초 내내 거듭 쳐 한 번이 없다.
    "amb_resonance": dict(
        bed=[("dark-cavern", "dark_cavern_ambient_002.ogg", 30.0, 40.0, 2.0, 0.0),
             ("wind1", "wind1.wav", 6.0, 40.0, 2.0, -4.0)],
        at=[(5.6, "bsb-church", "0135.ogg", 9.0, BELL_FAR), (24.1, "bsb-church", "0135.ogg", 6.0, BELL_FAR)],
    ),
    # 뿌리의 안쪽(0386 8절 · 9절 6): 울림보다 따뜻하고 좁다 — 같은 동굴의 낮은 고리를 다른 구간(75초부터 — 울림은 30초부터)에서 바탕으로,
    # 폰에서도 들리는 합성 바람을 울림보다 얇게(−4.5dB · 다른 구간 — 드론만이면 300Hz 위 0.03이다. 물방울 고리를 바탕에 깔면 그 봉우리에
    # 막혀 −26 LUFS에 못 미친다) · 뿌리가 조이는 낮은 삐걱임(나무 삐걱 · 문 삐걱을 옥타브 남짓 내려 늘이고 높은 대역을 깎은 것 — 다섯,
    # 사이를 고르지 않게) · 먼 물방울(물방울 고리에서 한 방울씩 잘라 높은 대역을 깎은 것 — 여섯) · 아주 멀리 종 한 번(16.3초 — 고리
    # 40초에 하나). 종은 길 안내 종(`knell` — 153 · 301Hz)의 같은 한 번 치기를 온음 내리고(136 · 268Hz — 울림의 둘째 종 182 · 358Hz와
    # 반대쪽, 울림판의 종 157 · 238 · 296Hz · 큰 종 252Hz와도 다르다) 700Hz 위를 깎아 울림의 종(1,200Hz · 봉우리 +6 ~ 9dB)보다 더 멀고
    # 작게(+4dB).
    "amb_inner": dict(
        bed=[("dark-cavern", "dark_cavern_ambient_002.ogg", 75.0, 40.0, 2.0, 0.0),
             ("wind1", "wind1.wav", 16.0, 40.0, 2.0, -4.5)],
        at=[(1.4, "dripping", "atmosbasement.mp3_.flac", 11.0, DRIP_FAR | {"cut": (2.25, 2.85)}),
            (3.2, "rd-metalwood", "x/wood_squeak_01.ogg", 8.0, CREAK_LOW),
            (8.9, "dripping", "atmosbasement.mp3_.flac", 9.0, DRIP_FAR | {"cut": (5.50, 6.10)}),
            (11.8, "rpg50", "x/OGG/creak2.ogg", 7.0, CREAK_LOW | {"rate": 0.55}),
            (14.6, "dripping", "atmosbasement.mp3_.flac", 10.0, DRIP_FAR | {"cut": (8.27, 8.90)}),
            (16.3, "bsb-church", "0135.ogg", 4.0, BELL_FARTHER),
            (23.3, "dripping", "atmosbasement.mp3_.flac", 8.0, DRIP_FAR | {"cut": (15.57, 16.20)}),
            (25.1, "rd-metalwood", "x/wood_squeak_02.ogg", 6.0, CREAK_LOW | {"rate": 0.6}),
            (30.7, "dripping", "atmosbasement.mp3_.flac", 11.0, DRIP_FAR | {"cut": (2.25, 2.85)}),
            (32.4, "rpg50", "x/OGG/creak1.ogg", 8.0, CREAK_LOW),
            (37.6, "dripping", "atmosbasement.mp3_.flac", 9.0, DRIP_FAR | {"cut": (19.04, 19.64)}),
            (38.2, "rpg50", "x/OGG/creak3.ogg", 5.0, CREAK_LOW | {"rate": 0.6})],
    ),
    # 빈 자리(0388 8절 · 9절 6): 뿌리의 안쪽보다 넓고 높다(모여든 곳) — 같은 동굴의 낮은 고리를 파일 머리(0초부터 — 울림 30초 · 뿌리의
    # 안쪽 75초)에서 얇게(−4dB) 깔고, 그 위에 팽팽한 실이 바람에 우는 높은 떨림: 뜻 모를 높은 음이 섞인
    # 바람(520Hz 언저리 — 폰에서도 들린다)을 바탕으로, 찬 바람의 우는 구간(800 ~ 2000Hz)을 얇게 한 겹 더. 종은 **아주 가까이 한 번**
    # (21.4초 — 고리 40초에 하나): 길 안내 종(`knell` 153 · 301Hz)의 같은 한 번 치기를 완전4도 내려(115 · 226Hz — 울림의 둘째 종
    # 182 · 358Hz · 뿌리의 안쪽 136 · 268Hz와 다르다) 높은 대역을 거의 깎지 않고(4000Hz) 크게(+12dB) — 모든 지역 가운데 가장 가깝게.
    "amb_seat": dict(
        bed=[("dark-cavern", "dark_cavern_ambient_002.ogg", 0.0, 40.0, 2.0, -4.0),
             ("windy-ambience", "windy_ambiance_0.ogg", 60.0, 40.0, 2.0, 0.0),
             ("cold-wind", "a_cold_wind.wav", 0.5, 40.0, 2.0, -5.0)],
        at=[(21.4, "bsb-church", "0135.ogg", 12.0, BELL_NEAR)],
    ),
    # 목마른 뿌리(0390 8절 · 9절 6): 마르고 건조한 바람 — 굴의 웅웅임도 물방울도 종도 없다. 넓은 바람(폰에서도 들린다) 위에 우는 바람의 다른
    # 구간(빈 자리는 60초부터)을 얇게, 느리게 부풀렸다 줄이고, 땅과 뿌리가 마르며 갈라지는 소리(나무 갈라짐을 느리게 돌려 낮춘 것 · 흙이 흘러내리는
    # 것)를 고르지 않게. 물소리는 여기 넣지 않는다 — 물이 흐르는 물길 곁에서만 `amb_water`로 난다(소리로도 "흐르나"가 읽히게).
    "amb_thirst": dict(
        bed=[("wind1", "wind1.wav", 17.5, 40.0, 2.0, 0.0),
             ("windy-ambience", "windy_ambiance_0.ogg", 112.0, 40.0, 2.0, -7.0)],
        swell=[(1, 2.0, 0.6), (3, 1.2, 2.1)],
        at=[(4.2, "wood-cracks", "x/wood_impact/crack02.mp3.flac", 9.0, CRACK_DRY),
            (10.9, "usc-dirt", USC_DIRT, 6.0, {"cut": (5.90, 7.40), "lowpass": 3000.0}),
            (17.3, "wood-cracks", "x/wood_impact/crack05.mp3.flac", 7.0, CRACK_DRY | {"rate": 0.5}),
            (18.1, "wood-cracks", "x/wood_impact/crack07.mp3.flac", 10.0, CRACK_DRY),
            (27.6, "usc-dirt", USC_DIRT, 5.0, {"cut": (0.45, 1.60), "lowpass": 2500.0}),
            (33.8, "wood-cracks", "x/wood_impact/crack09.mp3.flac", 8.0, CRACK_DRY | {"rate": 0.55})],
    ),
    # 뿌리 아래(0392 7절 · 9절 9 — 제 소리): **깊은 곳의 낮은 울림과 가장 가까운 종.** 바탕은 어느 지역도 쓰지 않은 싱잉볼 한 번 치기를
    # 두 배 느리게 돌려(305 · 866Hz → 152 · 433Hz — 낮은 배음이 길 안내 종 `knell`의 153Hz와 같은 음이고, 이 지역의 종 102Hz는 그 완전5도
    # 아래다. 세 배 느리게(102 · 289Hz)는 300Hz 위가 0.08이라 폰에서 안 들렸다) 사그라드는 세기를 고르게 편 울림(`BOWL_HUM` — 돌린 뒤
    # 14초부터: 치는 소리가 지난 자리). 그 밑에 울림 · 뿌리의 안쪽 · 빈 자리가 깔던 굴의 낮은 고리를 그 셋이 쓰지 않은
    # 구간(52초부터)에서 얇게, 위에 높은 대역을 깎은 바람을 아주 얇게(울림만이면 숨이 없다 — 깎은 것은 비트를 아끼려는 것이기도 하다).
    # 종은 **가장 가깝고 가장 낮게** 한 번: 길 안내 종(`knell` 153 · 301Hz)의 같은 한 번 치기를 완전5도 내려(102 · 201Hz — 빈 자리 115 · 226Hz ·
    # 뿌리의 안쪽 136 · 268Hz · 울림 182 · 358Hz보다 낮다) 높은 대역을 깎지 않고 가장 크게(+13dB — 빈 자리 +12dB).
    # 길이는 환경음 예산(ogg 3.0MB — `report`)이 정한다: 앞의 열하나가 2.88MB를 쓴다. 울림은 음이 또렷해 소음보다 비트가 적게 들어
    # 임시 고리(14초 · 107KB)와 같은 크기 안에서 고리가 길어졌다. 들어 보지 못하고 잰 수(수준 · 대역 · 이음매)로 골랐다(0392 9절 9).
    "amb_below": dict(
        bed=[("bsb-bowl", "1109.ogg", 14.0, BELOW_LEN, 3.0, 0.0, BOWL_HUM),
             ("dark-cavern", "dark_cavern_ambient_002.ogg", 52.0, BELOW_LEN, 3.0, -5.0, {"lowpass": 1200.0}),
             ("wind1", "wind1.wav", 24.0, BELOW_LEN, 3.0, -9.0, {"lowpass": 2400.0})],
        swell=[(1, 1.5, 0.4), (2, 0.8, 2.6)],
        at=[(7.4, "bsb-church", "0135.ogg", 13.0, BELL_BELOW)],
    ),
    # 흐르는 물길(0390 6절): 작은 개울의 한 구간을 고리로 — 물이 흐르는 물길 곁에서만, 가까울수록 크게(화롯불과 같은 틀).
    "amb_water": dict(
        bed=[("bsb-brooklet", "0864.ogg", 20.0, 24.0, 2.0, 0.0)],
        at=[],
    ),
    # 화롯불(A6): 장작불 고리 전체(29초 — 폰에서 약하다) 위에 타닥거림을 고르지 않게.
    "amb_fire": dict(
        bed=[("fireplace", "fire.wav", None, 1, 0.25, 0.0)],
        at=[(3.7, "fire-crackling", "fire-1.wav", 12.0), (9.9, "fire-crackling", "fire-1.wav", 8.0),
            (14.2, "fire-crackling", "fire-1.wav", 10.0), (21.5, "fire-crackling", "fire-1.wav", 6.0),
            (25.6, "fire-crackling", "fire-1.wav", 9.0)],
    ),
}

# 효과음(0303 — 둘째 듣기에서 "좋다"를 받은 것): 이름 → 변형들. 변형 하나 = (출처, 파일, 시작 초, 끝 초 | None = 파일 끝, 끝을 줄이는 초).
# 산출물은 `assets/sfx/<이름>_<n>.ogg`(네이티브 — 바이너리 안) · `.mp3`(웹 — wasm 안. 효과음은 첫 프레임 전에 다 푼다, `sfx::Sfx::load`).
# 모노 · 자른 구간에서 첫 어택(봉우리의 20%)부터 · 앞 2ms · 끝을 줄인다. 크기는 **50ms 창의 K 가중 크기가 가장 큰 곳**(짧은 소리라 통합
# LUFS는 못 쓴다 — 400ms 블록)을 옛 맞힘 소리(`enemy_hit_*.wav` — nail의 CC0)에 맞추고 봉우리 −1dBFS에서 멈춘다 — 그래서 `src/sfx.rs`의
# 크기 칸은 "맞힘보다 얼마나"로 읽는다. 어느 사건이 어느 이름을 내는지는 `src/app/cue.rs`(0303 표).
USC_ARROWS = "WEAPArro_Five arrows whoosh by_CS_USC.flac"
USC_TOLLS = "R04-59-Short Bell Tolls.flac"
USC_STABS = "R26-30-Sword Stabs or Scrapes.flac"
HITS = "hits-punches"
SWISH = "swishes"
# 0319: 조용히 낼 발소리 · 딸깍 — 기준까지 끌어올리려 어택을 누르지 않는다(봉우리까지만, 모자란 크기는 `src/sfx.rs`의 크기 칸이).
SOFT = {"lim": 1.0}
SFX = {
    # 활 · 쇠뇌의 탄(R2-S1a-4): 다섯 대가 지나가는 녹음에서 한 대씩 셋.
    "arrow": [("usc-arrows", USC_ARROWS, 1.25, 1.85, 0.08), ("usc-arrows", USC_ARROWS, 2.45, 2.95, 0.08),
              ("usc-arrows", USC_ARROWS, 3.50, 4.05, 0.08)],
    # 활 · 쇠뇌를 든 손의 맞힘(R2-S1a-5): 나무에 박히는 둔한 탁.
    "arrow_hit": [("usc-arrows", "WEAPArro_Hard arrow thud into wooden po_CS_USC.flac", 0.30, None, 0.08)],
    # 날붙이를 든 손의 맞힘(R2-S1b-1 · 2 · 4 · 6): 찌름 셋(USC) · 베는 칼 · 마체테 · 칼 소리(마체테 9 · 14는 너무 얇고 뾰족해 맞힘의
    # 크기까지 올리지 못했다 — 넣으면 한 이름의 변형을 같은 크기로 맞추느라 모두가 5dB 작아진다).
    "blade_hit": [("usc-swords", USC_STABS, 11.95, 12.50, 0.08), ("usc-swords", USC_STABS, 18.85, 19.45, 0.08),
                  ("usc-swords", USC_STABS, 23.15, 23.70, 0.08), ("bsb-sword", "0127.ogg", 0.0, None, 0.08),
                  ("machete", "machete_vs_spatula_4.wav", 0.0, None, 0.05),
                  ("melee3", "x/melee sounds/sword sound.wav", 0.0, None, 0.05)],
    # 마법(R2-S2m — CC0 후보가 없어 CC-BY): 마법탄 · 저주탄 · 가시 씨앗 · 신성한 빛을 부름 · 신성한 빛이 꽂힘.
    "magic": [("virix", "x/Misc 02.wav", 0.0, None, 0.1)],
    "curse": [("leohpaz", "25_wind_01.ogg", 0.0, 1.2, 0.3)],
    "seed": [("leohpaz", "30_earth_02.ogg", 0.0, 1.6, 0.3)],
    "light": [("leohpaz", "45_charge_05.ogg", 0.0, 1.8, 0.5)],
    "smite": [("smite", "Magic Smite.wav", 0.5, 2.3, 0.3)],
    # 회복(R2-S2h-1 · 5): 되찾는 생기 · 화로에서 쉼.
    "mend": [("healing", "health_restore.wav", 0.0, 2.1, 0.3),
             # 0318 I-4: 번갈아 나는 둘째 — 탄산수의 보글거림(1.8초까지). 뾰족해 리미터 6dB에서 -13.7dB에 멈춰, 둘 다 그 크기로 맞는다.
             ("bsb-sparkling", "0230.ogg", 0.1, 2.6, 0.6, {"max": 1.8})],
    "rest": [("bsb-chimes", "2079.ogg", 0.0, None, 0.2)],
    # 얼음(R2-S2i-1 · 3 · 6): 얼어붙음(금 가는 얼음 셋) · 서리를 부름 · 서리가 무는 순간 · 언 것이 깨짐.
    "frost": [("bsb-ice", "2205.ogg", 0.55, 0.85, 0.08), ("bsb-ice", "2205.ogg", 1.10, 1.30, 0.05),
              ("bsb-ice", "2205.ogg", 1.30, 1.50, 0.08),
              # 0318 J-5: 다른 결 — 언 풀을 밟는 바삭(다른 셋과 같은 크기로 내려 맞는다).
              ("bsb-frozen-grass", "0882.ogg", 10.65, 11.55, 0.2)],
    "ice_cast": [("ice-spells", "x/ice.wav", 0.0, None, 0.1)],
    "ice_snap": [("ice-spells", "x/coldsnap.wav", 0.0, 0.55, 0.1)],
    "shatter": [("glass", "glass_breaking.wav", 0.0, None, 0.15),
                # 0318 J-2 · J-3: 다른 결 — 도자기가 떨어져 깨짐 둘 · 둔한 큰 유리판(1.2초까지).
                ("usc-ceramics", "CERMCrsh_Pottery fall and breaks; several takes_CS_USC.flac", 3.9, 5.75, 0.4, {"max": 1.2}),
                ("usc-ceramics", "CERMCrsh_Pottery fall and breaks; several takes_CS_USC.flac", 7.15, 8.95, 0.4, {"max": 1.2}),
                ("usc-glass", "GLASCrsh_Large pane of glass breaks; dull; sweetener_CS_USC.flac", 0.0, 2.6, 0.5, {"max": 1.2})],
    # 뿌리 · 흙(R2-S2r-2 · 3 · 4): 뿌리가 깨고 솟는 나무 소리 셋 · 땅을 치는 부서짐 넷 · 무너지는 흙과 돌 둘.
    "root": [("splatter", "x/extreme_splatter/crack12.mp3.flac", 0.14, 0.70, 0.12),
             ("splatter", "x/extreme_splatter/crack12.mp3.flac", 0.87, 1.25, 0.10),
             ("splatter", "x/extreme_splatter/crack11.mp3.flac", 0.03, 0.65, 0.15)],
    "earth": [("crunch", f"x/impcrunch/impactcrunch0{i}.mp3.flac", 0.0, None, 0.1) for i in (1, 3, 4, 5)],
    "rubble": [("usc-dirt", USC_DIRT, 5.90, 7.40, 0.6), ("usc-dirt", USC_DIRT, 0.45, 1.60, 0.5)],
    # 광차(R2-S5-2 · 3 · 4): 떠나는 수레 셋(굴러가는 녹음의 앞 3초 남짓).
    "cart": [("usc-carts", "R20-26-Metal Freight Cart.flac", 0.30, 3.80, 1.0),
             ("usc-carts", "R29-10-Large Cart or Ore Car Roll By.flac", 22.0, 25.5, 1.0),
             ("usc-carts", "R29-14-Empty Metal Cart Rumbles By.flac", 0.0, 3.5, 1.0)],
    # 녹음된 종(R2-S7-2 · 7 · 8, 0296 142-4a): 길 안내의 큰 종 = 교회 종의 마지막 한 번(꼬리까지) · 큰 기술 큰 종 = 한 시 종 ·
    # 울림 = 짧은 타종 셋.
    "knell": [("bsb-church", "0135.ogg", 9.98, 15.5, 2.0)],
    "bell": [("bsb-bell", "3446.ogg", 0.0, 4.5, 1.5)],
    "toll": [("usc-bells", USC_TOLLS, 2.15, 3.45, 0.4), ("usc-bells", USC_TOLLS, 6.40, 7.70, 0.4),
             ("usc-bells", USC_TOLLS, 10.65, 11.95, 0.4)],
    # ---- 0317: 첫 듣기(0296)의 "좋다" 가운데 짓지 않았던 것.
    # 뭉툭한 맞힘(S1-4 · S1-5 — 망치 · 지팡이 · 완드 · 맨손 · 빈손): 주먹 다섯(Independent.nu — 어택이 빠르고, 원본이 깎이지 않았고,
    # 300Hz 위가 넉넉하고, 맞힘의 크기까지 1.5dB 안으로 올라오는 것) + 판지를 친 탁 하나(StarNinjas — 열 가운데 리미터 6dB로 가장 가까이
    # 올라오는 것, 나머지는 3.4~10dB 모자라 한 이름의 변형을 모두 끌어내린다). 37 hits의 19~25 · 33~37은 원본의 봉우리가 깎여(평평한 꼭대기
    # 수백 표본) 뺐다.
    "blunt_hit": [(HITS, "x/hits/hit09.mp3.flac", 0.10, 0.55, 0.12), (HITS, "x/hits/hit10.mp3.flac", 0.0, 0.45, 0.12),
                  (HITS, "x/hits/hit11.mp3.flac", 0.10, 0.55, 0.12), (HITS, "x/hits/hit14.mp3.flac", 0.08, 0.55, 0.12),
                  (HITS, "x/hits/hit31.mp3.flac", 0.12, 0.55, 0.12),
                  ("impact-blocks", "x/impact.9.ogg", 0.40, 0.85, 0.08)],
    # 휘두름(S1-6 — 묶음의 "가벼운 넷 · 무거운 아홉"): 가벼운 것은 10 · 11 · 13(12는 구르기 `dodge_0`과 같은 파일 — nail이 쓴 것), 무거운
    # 것은 300Hz 위가 남는 둘(4 · 9 — 나머지 일곱은 300Hz 위 0.01~0.07이라 폰에서 거의 안 들린다).
    "swing": [(SWISH, "x/swishes/swish-10.wav", 0.0, None, 0.03), (SWISH, "x/swishes/swish-11.wav", 0.0, None, 0.03),
              (SWISH, "x/swishes/swish-13.wav", 0.0, None, 0.03)],
    "swing_heavy": [(SWISH, "x/swishes/swish-4.wav", 0.0, None, 0.04), (SWISH, "x/swishes/swish-9.wav", 0.0, None, 0.04)],
    # 불(S2-4 · S2-5): 불이 붙음(화상 · 불길 · 불티) = 확 붙는 불, 불을 댕김(불씨 스킬의 시동) = 성냥 같은 불꽃 점화.
    "fire": [("catching-fire", "flame_0.ogg", 0.0, None, 0.12)],
    "ignite": [("flare-ignition", "ignition.flac", 0.0, None, 0.25)],
    # 흡수(S2-7): 기운을 빨아들이는 소리의 앞 0.7초(떼를 치는 동안 잦게 나므로 짧게).
    "drain": [("energy-drain", "x/qubodup-PowerDrain/flac/qubodup-PowerDrain.flac", 0.0, 0.7, 0.3)],
    # ---- 0318: 셋째 듣기의 "좋다"(묶음 A~K). 자른 자리는 미리 듣기 조각(records.json)과 같다.
    # A 다 참 · 딱 맞음: 쇠를 친 '팅'(bing · clink — 딱 맞춘 받아치기) · 칼을 뽑는 '스릉'(궁극기가 참 · 몰아치기).
    "ping": [("metal-impact", "bing1.wav", 0.0, 0.72, 0.15), ("metal-impact", "clink2.wav", 0.0, 0.26, 0.05)],
    "ready": [("bsb-sword-slide", "0129.ogg", 0.0, 1.07, 0.15)],
    # B 손에 돌아옴: 가죽 · 나무 · 쇠의 탁(USC 둘 — 창 · 던진 것이 손에). 손바닥 탁(Slaps, B-2)은 리미터 6dB로 내내 눌러도 기준보다
    # 8dB 작아(-16.1dB) 뺐다 — 넣으면 한 이름의 변형을 모두 끌어내린다. 가죽 · 나무 탁(B-4)은 원본 바닥이 -30dBFS까지 올라와 뺐다.
    # 부메랑이 지나가는 바람(B-1)은 던진 것이 돌아서는 순간에.
    "catch": [("usc-foley4", "R27-05-Foley Hits - Leather Wood Metal.flac", 4.5, 5.05, 0.1),
              ("usc-foley4", "R27-05-Foley Hits - Leather Wood Metal.flac", 11.3, 12.15, 0.15)],
    "boomerang": [("bsb-boomerang", "2032.ogg", 0.95, 2.75, 0.3)],
    # C 방패가 튐: 쇠가 부딪는 '쨍' 둘(울림은 1초까지) · 탄이 튀는 '퓽' 둘.
    "bounce": [("metal-clangs", "x/clang - Marker #1.wav", 0.0, 2.2, 0.4, {"max": 1.0}),
               ("metal-clangs", "x/clang - Marker #5.wav", 0.0, 2.0, 0.4, {"max": 1.0}),
               ("usc-bullets", "BLLTRico_Rifle ricochets_CS_USC.flac", 0.15, 1.25, 0.25),
               ("usc-bullets", "BLLTRico_Rifle ricochets_CS_USC.flac", 5.15, 6.3, 0.25)],
    # D 메아리 · 울림: 싱잉볼(메아리를 부름) · 울리는 파동 둘(메아리 고리) · 징(기도 · 값의 마지막 고동).
    "echo_hum": [("bsb-bowl", "1109.ogg", 1.5, 6.5, 1.5, {"max": 4.0})],
    "echo_ring": [("usc-scifi", "R04-56-Synthesized Wave.flac", 1.85, 4.1, 0.6, {"max": 1.6}),
                  ("usc-scifi", "R19-15-Fantasy Tones with Reverb.flac", 3.0, 5.3, 0.6, {"max": 1.6})],
    "gong": [("bsb-gong", "1482.ogg", 0.05, 5.0, 1.0, {"max": 2.5})],
    # E 숨 · 말: 거꾸로 돌린 속삭임(말씀을 부름 — 뜻을 알아들을 수 없게) · 들이쉬고 내쉬는 숨(북돋움).
    "word": [("usc-voices", "R21-27-Man Whispers.flac", 4.9, 6.5, 0.2, {"rev": True})],
    "breath": [("usc-voices", "R15-52-Man Breathing In and Out.flac", 9.5, 10.9, 0.3)],
    # F 사슬이 풀림: 쇠가 부서지는 한 방 + 0.12초 뒤 쏟아지는 사슬.
    "unchain": [("mix", [(("usc-metal", "METLCrsh_Large hard metal crash; optical_CS_USC.flac", 0.0, 1.45, 0.3), 0.0, 0.0),
                         (("usc-redmetal", "R16-33-Chains Dragging.flac", 7.0, 8.6, 0.4), 0.12, -2.0)])],
    # G 시작 · 그늘: 잦아들어 멈추는 잡음(궁극기를 엶) · 유령 바람(그늘을 부름) · 순간이동 '슝'(그늘이 문다 · 틈의 고동).
    "ult_start": [("usc-scifi", "R20-48-Noise Slows to Full Stop.flac", 0.0, 2.2, 0.3)],
    "shade": [("usc-magic", "MAGElem_Spooky eerie ghost wind; synthesized tape_CS_USC.flac", 0.4, 3.4, 0.6, {"max": 2.0})],
    "shade_hit": [("teleport", "teleport.wav", 0.0, 1.62, 0.3, {"max": 1.0})],
    # H 광차가 온다(예고 1초): 바퀴가 철로를 딸깍 둘 · 화물차 · 서는 쇳소리. 잦게 나므로 넷을 번갈아, 1초까지.
    "cart_warn": [("usc-trains", "TRNClak_Train wheels clicking ; isolated sweetener_CS_USC.flac", 0.02, 1.45, 0.25, {"max": 1.0}),
                  ("usc-redtrains", "R20-46-Train Wheels Clicking on Tracks.flac", 2.0, 3.2, 0.3, {"max": 1.0}),
                  ("bsb-freight", "3341.ogg", 7.3, 9.0, 0.15, {"max": 1.0}),
                  ("usc-trains", "TRNBrake_Train wheels stopping hard; rusty squeaks_CS_USC.flac", 0.22, 1.6, 0.3, {"max": 1.0})],
    # K 종지기의 깨진 종: 삐걱이는 쇠종 둘(2초까지).
    "cracked_bell": [("usc-bellcreak", "R05-01-Metal Bell with Creaking.flac", 0.28, 3.2, 0.8, {"max": 2.0}),
                     ("usc-bellcreak", "R05-01-Metal Bell with Creaking.flac", 8.95, 11.8, 0.8, {"max": 2.0})],
    # ---- 0319: 첫 듣기(0296)의 "좋다" 가운데 남은 것.
    # S3 발소리 — 지역의 바닥마다(`StageDef::steps`). 자주 나니 변형을 여럿. 나무 바닥 셋(TinyWorlds wood)은 원본 바닥이 -21~-28dBFS
    # · 300Hz 위 0.10~0.14라, 모래 L2 · L3 · R3은 바닥이 -25~-29dBFS라 뺐다.
    "step_stone": [("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-StoneL1.flac", 0.0, None, 0.05, SOFT),
                   ("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-StoneL2.flac", 0.0, None, 0.05, SOFT),
                   ("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-StoneR1.flac", 0.0, None, 0.05, SOFT),
                   ("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-StoneR3.flac", 0.0, None, 0.05, SOFT)],
    "step_earth": [("rpg50", "x/OGG/footstep00.ogg", 0.0, None, 0.05, SOFT), ("rpg50", "x/OGG/footstep01.ogg", 0.0, None, 0.05, SOFT),
                   ("rpg50", "x/OGG/footstep04.ogg", 0.0, None, 0.05, SOFT), ("rpg50", "x/OGG/footstep08.ogg", 0.0, None, 0.05, SOFT)],
    "step_leaves": [("tw-steps", "x/leaves01.ogg", 0.0, None, 0.05, SOFT), ("tw-steps", "x/leaves02.ogg", 0.0, None, 0.05, SOFT),
                    ("tw-steps", "x/mud02.ogg", 0.0, None, 0.05, SOFT)],
    "step_moss": [("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-SandL1.flac", 0.0, None, 0.05, SOFT),
                  ("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-SandR1.flac", 0.0, None, 0.05, SOFT),
                  ("fantozzi-steps", "x/Fantozzi-footsteps/flac/Fantozzi-SandR2.flac", 0.0, None, 0.05, SOFT)],
    # S3 착지: 무게가 300Hz 아래뿐(0.01)이라 앱이 그 바닥의 발소리를 같이 낸다.
    "land": [("jump-land", "jumpland.wav", 0.0, None, 0.08)],
    # S4 적이 쓰러질 때의 목소리 — 옛 쓰러짐(`enemy_die`, 300Hz 위 0.00) 위에 몸의 갈래마다 한 겹. 나무 · 뿌리의 몸(잔재 · 꼬투리) =
    # 마른 나무가 꺾임, 짐승(가시짐승 · 등딱지짐승 · 사슴 · 이끼먹이) = 짐승의 마지막 소리, 재활동체(되풀이꾼 · 등짐꾼) = 낮은 괴물 소리.
    "voice_wood": [("wood-cracks", "x/wood_impact/crack01.mp3.flac", 0.0, 0.5, 0.15),
                   ("wood-cracks", "x/wood_impact/crack02.mp3.flac", 0.45, 1.0, 0.15),
                   ("wood-cracks", "x/wood_impact/crack03.mp3.flac", 0.0, 0.55, 0.15)],
    "voice_beast": [("rd-creature2", "x/die_01.ogg", 0.0, None, 0.1), ("rd-creature2", "x/die_02.ogg", 0.0, None, 0.1),
                    ("rd-creature2", "x/die_04.ogg", 0.0, None, 0.1)],
    "voice_risen": [("ogre-monster", "x/Monster-Sounds-Volume-2/Monster-1.wav", 0.0, None, 0.1),
                    ("ogre-monster", "x/Monster-Sounds-Volume-2/Monster-4.wav", 0.0, None, 0.1),
                    ("ogre-monster", "x/Monster-Sounds-Volume-2/monster-15.wav", 0.0, None, 0.1)],
    # S4 문지기가 깨어날 때의 포효(땅울림 위에 — 앞 2.6초).
    "roar": [("deep-roar", "monster_roar.wav", 0.0, 3.2, 0.8, {"max": 2.6})],
    # S5 세계의 물건: 장치를 당김(쇠 걸쇠) · 문이 처음 열림(돌문) · 상자가 열림(자물쇠) · 무기를 바꿔 듦(칼을 뽑음 둘).
    # 굴러가는 바위(S5-3)는 원본 바닥이 -19 · -26dBFS · 300Hz 위 0.07 · 0.13이라 뺐다(내려가는 길은 합성 땅울림 그대로).
    "lever": [("rpg50", "x/OGG/metalLatch.ogg", 0.0, None, 0.05, SOFT)],
    "stone_door": [("stone-door", "stone_door.ogg", 0.0, None, 0.2)],
    "chest_open": [("rd-metalwood", "x/lock_open_01.ogg", 0.0, None, 0.1)],
    "swap": [("rpg50", "x/OGG/drawKnife1.ogg", 0.0, None, 0.05), ("rpg50", "x/OGG/drawKnife2.ogg", 0.0, None, 0.05)],
    # S6 UI — 첫 게임의 옛 WAV(`ui_move` · `ui_confirm` · `ui_back` · `deny` · `pickup`)를 바꾼다. 고르기는 자주 나니 짧은 딸깍 둘.
    "ui_move": [("lamb-ui", "x/ui_ogg/click_3.ogg", 0.0, None, 0.03, SOFT), ("lamb-ui", "x/ui_ogg/click_4.ogg", 0.0, None, 0.03, SOFT)],
    "ui_confirm": [("joth-ui", "x/Menu Confirm.mp3", 0.0, None, 0.08)],
    "ui_back": [("chimey", "x/Chime_Cancel.mp3", 0.0, None, 0.3, {"max": 0.8})],
    "deny": [("joth-ui", "x/Menu Error.mp3", 0.0, None, 0.08)],
    "pickup": [("joth-ui", "x/Item Pickup.mp3", 0.0, None, 0.08)],
    "level_up": [("joth-ui", "x/Level Up.mp3", 0.0, 2.6, 0.8, {"max": 2.0})],
    "learn": [("joth-ui", "x/Ability Learn.mp3", 0.0, 2.4, 0.6, {"max": 1.8})],
}
# 효과음이 맞추는 크기의 기준 — 옛 맞힘 소리(커밋된 파일, 원본이 아니다).
SFX_REF = ["enemy_hit_0.wav", "enemy_hit_1.wav"]
# 뾰족한 소리를 기준까지 올릴 때 리미터가 누르는 가장 깊은 값(dB).
SFX_LIMIT_DB = 6.0
# 이 표가 만들지 않는 옛 효과음(첫 게임 nail의 CC0 WAV를 그대로 — 0064 M5, `assets/LICENSES.md`).
# 0319: UI 넷(`ui_move` · `ui_confirm` · `ui_back` · `deny`)과 줍기(`pickup`)는 녹음으로 바꿨다.
SFX_LEGACY = ["buy_0", "chest_0", "dodge_0", "enemy_die_0", "enemy_die_1", "enemy_die_2", "enemy_hit_0",
              "enemy_hit_1", "hurt_0", "hurt_1"]

# 인코딩: 곡은 0295의 값(ogg q4 · mp3 V5), 환경음은 소음에 가까워 비트가 많이 든다 — 한 단 낮춘다(예산 2.5MB/형식 — 0386).
ENC_MUSIC = {"ogg": ["-c:a", "libvorbis", "-q:a", "4"], "mp3": ["-c:a", "libmp3lame", "-q:a", "5"]}
ENC_AMB = {"ogg": ["-c:a", "libvorbis", "-q:a", "2"], "mp3": ["-c:a", "libmp3lame", "-q:a", "7"]}
# 효과음은 곡과 같은 질(짧아서 크기는 작다).
ENC_SFX = ENC_MUSIC
# 크기 예산(0295 5.4절, 형식마다 MB).
# 환경음은 0386(뿌리의 안쪽)에서 2.0 → 2.5: 0295의 어림은 고리 여섯이었고 지금은 여덟(지역 여섯 + 서막 숲 + 화롯불)이다 — 웹은
# 지역에 들 때 그 하나만 받고, 네이티브의 더해지는 몫은 0295의 +17MB 안이다.
# 0390(목마른 뿌리)에서 2.5 → 3.0: 지역 둘이 더 늘었고(빈 자리 · 목마른 뿌리) 물길 곁의 물소리가 따로 하나 — 까닭은 같다.
# 곡은 0406(보스전 음악)에서 13.0 → 14.5: 0295의 어림은 문지기 곡이 한 짝일 때다. 웹은 그 싸움이 가까울 때 그 곡만 받고, 네이티브의
# 곡 + 환경음(16.8MB)은 아직 0295의 +17MB 안이다 — 다음 곡은 들지 않는다.
# native = 바이너리에 드는 곡 + 환경음의 ogg(0295의 +17MB). 효과음은 여기 세지 않고 제 상한(sfx)이 묶는다 — 0295의 줄은 효과음까지였다(0406 보탬).
BUDGET = {"amb": 3.0, "music": 14.5, "sfx": 1.5, "native": 17.0}


# ---------- 받기 · 확인 ----------

def http(url, binary=False):
    # 받는 주소에 빈칸 · &가 든 곳(Internet Archive의 파일 이름)은 길 부분만 감싼다.
    url = urllib.parse.quote(url, safe=":/%?=")
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=120) as r:
        data = r.read()
    return data if binary else data.decode("utf-8", "replace")


def local_name(url):
    return urllib.parse.unquote(url.rsplit("/", 1)[-1])


def oga_licences(page_html):
    """OpenGameArt 페이지의 라이선스 칸에 적힌 이름들."""
    m = re.search(r"field-name-field-art-licenses.*?</div></div></div>", page_html, re.S)
    return re.findall(r"license-name'>([^<]+)<", m.group(0)) if m else []


# OpenGameArt 라이선스 칸의 이름(표의 `licence` → 칸에 적힌 글).
OGA_LABEL = {"CC0": "CC0", "CC BY 3.0": "CC-BY 3.0", "CC BY 4.0": "CC-BY 4.0"}


def plain_text(page_html):
    return html.unescape(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", page_html)))


def licence_seen(key, s):
    """그 곳의 라이선스를 읽는다: (읽은 것, 표의 라이선스와 맞나, 받는 주소가 그 곳에 걸려 있나)."""
    want = s.get("licence", "CC0")
    site = s.get("site", "oga")
    if site == "oga":
        page = http(s["page"])
        lic = oga_licences(page)
        links = all(html.escape(u, quote=False) in page or u in page for u in s["get"])
        return f"라이선스 칸 {lic}", lic == [OGA_LABEL[want]], links
    if site == "archive":
        # 항목의 메타데이터: licenseurl(올린 이의 주장 — USC 묶음은 Archive 직원 계정이 올렸다, KB) + 파일 목록.
        item = s["page"].rsplit("/", 1)[-1]
        meta = json.loads(http(f"https://archive.org/metadata/{item}"))
        url = meta["metadata"].get("licenseurl", "")
        names = {f["name"] for f in meta["files"]}
        links = all(urllib.parse.unquote(u.split(f"/{item}/", 1)[1]) in names for u in s["get"])
        ok = want == "CC0" and url.rstrip("/").replace("http://", "https://") == CC0_URL.rstrip("/")
        return f"licenseurl {url}", ok, links
    if site == "bigsoundbank":
        page = http(s["page"])
        text = plain_text(page)
        links = all(u.replace(BSB, "/") in page for u in s["get"])
        return "License CC0" if "License CC0" in text else "License ?", want == "CC0" and "License CC0" in text, links
    if site == "incompetech":
        # FAQ의 크레딧 꼴(곡 전부 CC BY 4.0) + 곡 목록(pieces.json)에 그 곡과 파일 이름이 있다.
        text = plain_text(http(s["page"]))
        form = "Licensed under Creative Commons: By Attribution 4.0" in text
        pieces = json.loads(http("https://incompetech.com/music/royalty-free/pieces.json"))
        links = all(any(p.get("filename") == local_name(u) and p.get("title") == s["title"] for p in pieces)
                    for u in s["get"])
        return "FAQ: By Attribution 4.0" if form else "FAQ ?", want == "CC BY 4.0" and form, links
    if site == "scottbuckley":
        # 곡 페이지: 라이선스 줄 + "Attribution format:" 아래의 표기 줄(크레딧은 그 줄로 시작한다) + 받는 주소(MP3 단추).
        page = http(s["page"])
        text = plain_text(page)
        form = "Creative Commons Attribution 4.0 International License" in text
        fmt = re.search(r"<pre>(.*?)</pre>", page, re.S)
        fmt = html.unescape(fmt.group(1)).strip() if fmt else ""
        ok = want == "CC BY 4.0" and form and bool(fmt) and s.get("credit", "").startswith(fmt)
        links = all(u in page for u in s["get"])
        return f"CC BY 4.0 · 표기 {fmt[:24]}…" if form else "라이선스 ?", ok, links
    sys.exit(f"{key}: 모르는 곳 {site}")


def check(keys=None):
    """출처를 다시 열어 라이선스를 본다(곳마다 — `licence_seen`). 하나라도 어긋나면 멈춘다 — 그 출처의 소리는 싣지 않는다.
    CC BY 출처는 크레딧 문구(`credit`)가 있어야 한다."""
    bad = []
    for key, s in SOURCES.items():
        if keys and key not in keys:
            continue
        try:
            seen, ok, links = licence_seen(key, s)
        except Exception as e:  # noqa: BLE001 — 못 연 곳은 그대로 알린다
            bad.append(f"{key}: 못 열었다({e})")
            continue
        want = s.get("licence", "CC0")
        if not ok:
            bad.append(f"{key}: {seen} — 표의 {want}와 다르다")
        if not links:
            bad.append(f"{key}: 받는 주소가 그 곳에 없다")
        if want != "CC0" and not s.get("credit"):
            bad.append(f"{key}: {want}인데 크레딧 문구가 없다")
        print(f"{'ok ' if ok and links else 'BAD'} {key:16} {want:10} {seen:28} {s['page']}")
        time.sleep(0.5)
    if bad:
        sys.exit("라이선스 확인 실패:\n  " + "\n  ".join(bad))
    print("모두 표의 라이선스와 같다 · 받는 주소가 그 곳에 있다")


def unpack(path, into):
    os.makedirs(into, exist_ok=True)
    if path.endswith(".zip"):
        with zipfile.ZipFile(path) as z:
            z.extractall(into)
    elif path.endswith(".7z"):
        try:
            import py7zr
            with py7zr.SevenZipFile(path) as z:
                z.extractall(into)
        except ImportError:
            subprocess.run(["7z", "x", "-y", f"-o{into}", path], check=True, stdout=subprocess.DEVNULL)


def fetch(folder, keys=()):
    for key, s in SOURCES.items():
        if keys and key not in keys:
            continue
        d = os.path.join(folder, key)
        os.makedirs(d, exist_ok=True)
        for url in s["get"]:
            path = os.path.join(d, local_name(url))
            if not os.path.exists(path):
                data = http(url, binary=True)
                time.sleep(1.0)
                with open(path, "wb") as f:
                    f.write(data)
                print(f"받음 {os.path.relpath(path, ROOT)}  {len(data) // 1024}KB")
            if path.endswith((".zip", ".7z")) and not os.path.isdir(os.path.join(d, "x")):
                unpack(path, os.path.join(d, "x"))


def src_path(folder, key, member):
    path = os.path.join(folder, key, member)
    if not os.path.exists(path):
        sys.exit(f"없다: {path} — `make_audio.py fetch`로 받는다({SOURCES[key]['page']})")
    return path


# ---------- 소리 셈 ----------

def decode(path, channels):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", str(channels), "-ar", str(SR), "-"],
        capture_output=True, check=True,
    ).stdout
    a = np.frombuffer(raw, dtype=np.float32).astype(np.float64)
    return a.reshape(-1, channels) if channels > 1 else a


def rms(a):
    return float(np.sqrt((a ** 2).mean()))


def db(x):
    return 20 * np.log10(max(x, 1e-12))


def k_level(a):
    """K 가중(BS.1770의 높은 선반 + 낮은 대역 자르기) 뒤의 RMS(dB). 겹끼리의 크기를 귀의 감도로 맞출 때만 쓴다."""
    def biquad(kind, fc, q, gain_db=0.0):
        k = np.tan(np.pi * fc / SR)
        if kind == "shelf":
            vh, vb = 10 ** (gain_db / 20), (10 ** (gain_db / 20)) ** 0.4996667741545416
            a0 = 1 + k / q + k * k
            return ([(vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
                    [1.0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0])
        a0 = 1 + k / q + k * k
        return [1 / a0, -2 / a0, 1 / a0], [1.0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0]

    spec = np.fft.rfft(a)
    z = np.exp(-2j * np.pi * np.fft.rfftfreq(len(a), 1.0))
    h = np.ones_like(z)
    for b, c in (biquad("shelf", 1681.974450955533, 0.7071752369554196, 3.999843853973347),
                 biquad("hp", 38.13547087602444, 0.5003270373238773)):
        h *= (b[0] + b[1] * z + b[2] * z * z) / (c[0] + c[1] * z + c[2] * z * z)
    power = (np.abs(spec * h) ** 2).sum() * 2 / len(a) ** 2
    return 10 * np.log10(max(power, 1e-20))


def k_filter(a):
    """K 가중으로 거른 표본(모노) — `k_level`과 같은 거르개를 시간 쪽으로."""
    mono = a.mean(axis=1) if a.ndim > 1 else a
    n = len(mono)
    spec = np.fft.rfft(mono, 2 * n)
    z = np.exp(-2j * np.pi * np.fft.rfftfreq(2 * n, 1.0))
    h = np.ones_like(z)
    for b, c in (_k_biquad("shelf", 1681.974450955533, 0.7071752369554196, 3.999843853973347),
                 _k_biquad("hp", 38.13547087602444, 0.5003270373238773)):
        h *= (b[0] + b[1] * z + b[2] * z * z) / (c[0] + c[1] * z + c[2] * z * z)
    return np.fft.irfft(spec * h, 2 * n)[:n]


def _k_biquad(kind, fc, q, gain_db=0.0):
    k = np.tan(np.pi * fc / SR)
    a0 = 1 + k / q + k * k
    if kind == "shelf":
        vh, vb = 10 ** (gain_db / 20), (10 ** (gain_db / 20)) ** 0.4996667741545416
        return ([(vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
                [1.0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0])
    return [1 / a0, -2 / a0, 1 / a0], [1.0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0]


def k_loud(a, win=0.05):
    """짧은 소리의 크기: K 가중 뒤 `win`초 창(겹쳐 미는) RMS의 가장 큰 값(dB)."""
    f = k_filter(a) ** 2
    n = max(1, min(int(SR * win), len(f)))
    c = np.concatenate([[0.0], np.cumsum(f)])
    return db(np.sqrt(max((c[n:] - c[:-n]).max() / n, 1e-24)))


def above_300(a):
    mono = a.mean(axis=1) if a.ndim > 1 else a
    p = np.abs(np.fft.rfft(mono)) ** 2
    f = np.fft.rfftfreq(len(mono), 1 / SR)
    return float(p[f > 300].sum() / max(p.sum(), 1e-20))


def fade_edges(a, s_in, s_out):
    a = a.copy()
    n_in, n_out = min(int(SR * s_in), len(a)), min(int(SR * s_out), len(a))
    shape = (-1, 1) if a.ndim > 1 else (-1,)
    if n_in:
        a[:n_in] *= np.linspace(0.0, 1.0, n_in).reshape(shape)
    if n_out:
        a[-n_out:] *= np.linspace(1.0, 0.0, n_out).reshape(shape)
    return a


def trim_silence(a, floor_db=-50.0, keep=0.02):
    """봉우리에서 `floor_db` 아래인 앞뒤를 자른다(조금 남긴다)."""
    env = np.abs(a).max(axis=1) if a.ndim > 1 else np.abs(a)
    loud = np.nonzero(env > env.max() * 10 ** (floor_db / 20))[0]
    pad = int(SR * keep)
    return a[max(loud[0] - pad, 0):loud[-1] + 1 + pad]


def limit(a, block=64, attack_db=1.0, release_db=0.03):
    """미리 보는 봉우리 리미터(첫 게임 0154의 것 그대로): 64표본 칸마다 −1dBFS를 넘지 않을 이득을 구하고, 내려갈 때는 칸마다 1dB씩
    미리, 올라올 때는 칸마다 0.03dB씩 움직인다. 이웃 칸의 최솟값을 써서 어느 표본도 −1dBFS를 넘지 않는다."""
    n = len(a)
    nb = -(-n // block)
    peak = np.abs(a).reshape(n, -1).max(axis=1)
    peak = np.pad(peak, (0, nb * block - n)).reshape(nb, block).max(axis=1)
    need = np.minimum(0.0, 20 * np.log10(PEAK / np.maximum(peak, 1e-9)))
    g = np.minimum(need, np.minimum(np.r_[0.0, need[:-1]], np.r_[need[1:], 0.0]))
    for i in range(nb - 2, -1, -1):
        g[i] = min(g[i], g[i + 1] + attack_db)
    for i in range(1, nb):
        g[i] = min(g[i], g[i - 1] + release_db)
    centers = np.arange(nb) * block + block / 2
    gain = 10 ** (np.interp(np.arange(n), centers, g) / 20)
    note = f"리미터 가장 깊게 {g.min():.1f}dB · 1dB 넘게 누른 시간 {(g < -1).mean() * 100:.2f}%"
    return a * (gain.reshape(-1, 1) if a.ndim > 1 else gain), note


def loop_of(a, start, length, xf):
    """`a`의 `start`부터 `length`초를 고리로: 끝 뒤의 `xf`초를 처음에 같은 힘으로 겹친다(끝 표본 다음이 처음으로 이어진다)."""
    i, n, x = int(SR * start), int(SR * length), int(SR * xf)
    if i + n + x > len(a):
        sys.exit(f"구간이 파일을 넘는다: {start}+{length}+{xf}초 > {len(a) / SR:.1f}초")
    out = a[i:i + n].copy()
    t = np.linspace(0.0, np.pi / 2, x).reshape((-1, 1) if a.ndim > 1 else (-1,))
    out[:x] = a[i + n:i + n + x] * np.cos(t) + out[:x] * np.sin(t)
    return out


def seam(a):
    """고리 이음매의 뜀(끝 표본 → 첫 표본)을 RMS에 견준 값."""
    mono = a.mean(axis=1) if a.ndim > 1 else a
    return abs(mono[0] - mono[-1]) / max(rms(mono), 1e-9)


# ---------- 쓰기 ----------

def lufs(path):
    """파일의 통합 크기(LUFS)."""
    out = subprocess.run(["ffmpeg", "-nostats", "-i", path, "-filter_complex", "ebur128", "-f", "null", "-"],
                         capture_output=True, text=True).stderr
    m = re.findall(r"I:\s+(-?[\d.]+) LUFS", out)
    return float(m[-1]) if m else float("nan")


def lufs_of(a):
    """표본의 통합 크기(LUFS — ffmpeg `ebur128`)."""
    ch = 2 if a.ndim > 1 else 1
    out = subprocess.run(
        ["ffmpeg", "-nostats", "-f", "f32le", "-ar", str(SR), "-ac", str(ch), "-i", "-", "-filter_complex", "ebur128",
         "-f", "null", "-"],
        input=a.astype("<f4").tobytes(), capture_output=True,
    ).stderr.decode("utf-8", "replace")
    m = re.findall(r"I:\s+(-?[\d.]+) LUFS", out)
    return float(m[-1])


def encode(name, a, enc, label, out=OUT):
    os.makedirs(out, exist_ok=True)
    ch = 2 if a.ndim > 1 else 1
    pcm = (np.clip(a, -1.0, 1.0) * 32767).astype("<i2").tobytes()
    sizes = []
    for ext, args in enc.items():
        path = os.path.join(out, f"{name}.{ext}")
        subprocess.run(
            ["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(SR), "-ac", str(ch), "-i", "-",
             "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact", *args, path],
            input=pcm, check=True,
        )
        sizes.append(f"{ext} {os.path.getsize(path) // 1024}KB")
    mid = a.mean(axis=1) if ch == 2 else a
    hi = above_300(a)
    warn = f"  ⚠ 300Hz 위 {hi:.2f} — 폰 스피커에서 약하다" if hi < PHONE_FLOOR else ""
    print(f"{name:16} {len(a) / SR:6.1f}s {'스테레오' if ch == 2 else '모노'}  {' · '.join(sizes)}  "
          f"RMS {db(rms(mid)):.1f}dB · 봉우리 {db(np.abs(a).max()):.1f}dB · {lufs(os.path.join(out, name + '.ogg')):.1f} LUFS · "
          f"300Hz 위 {hi:.2f} · 이음매 {seam(a):.3f}  ← {label}{warn}")


def make_music(folder, name, key, member, loop):
    a = decode(src_path(folder, key, member), 2)
    edge = 0.005
    # 크기를 재는 소리 — ("as", 파일)이면 그 파일(같이 도는 두 판을 같은 배로).
    yard = None
    if isinstance(loop, tuple) and loop[0] == "as":
        yard = decode(src_path(folder, key, loop[1]), 2)
    elif loop is False:
        a = trim_silence(a)
    elif isinstance(loop, tuple) and loop[0] == "xfade":
        _, start, length, xf = loop
        a = loop_of(a, start, length, xf)
        # 고리의 이음매는 교차가 메운다 — 앞뒤를 내리지 않는다.
        edge = 0.0
    elif isinstance(loop, tuple) and loop[0] == "phrase":
        _, start, end, release = loop
        a = fade_edges(a[int(SR * start):int(SR * end)], 0.0, release)
    elif loop is not True:
        sys.exit(f"{name}: 모르는 고리 {loop!r}")
    a, note = limit(a * 10 ** ((MUSIC_LUFS - lufs_of(a if yard is None else yard)) / 20))
    print(f"  {name}: {note} · 풀면 {len(a) * 8 / 1e6:.1f}MB(스테레오 f32)")
    encode(name, fade_edges(a, edge, edge), ENC_MUSIC, f"{SOURCES[key]['author']} — {member}")


def make_sting(folder, name, key, member, max_s, tail):
    if isinstance(member, tuple):
        _, whole, bed, start, end = member
        a = decode(src_path(folder, key, whole), 2) - decode(src_path(folder, key, bed), 2)
        a = a[int(SR * start):int(SR * end)]
        member = f"{whole} − {bed}, {start} ~ {end}초"
    else:
        a = decode(src_path(folder, key, member), 2)
    a = trim_silence(a)[: int(SR * max_s)]
    a, note = limit(a * 10 ** ((MUSIC_LUFS - lufs_of(a)) / 20))
    print(f"  {name}: {note}")
    encode(name, fade_edges(a, 0.005, tail), ENC_MUSIC, f"{SOURCES[key]['author']} — {member}")


def bed_shape(a, opt):
    """바탕 겹의 덧(0392 — 뿌리 아래): rate = 빨리 돌리는 배(1 아래면 느리게 — 음이 내려가고 길어진다. 시작 · 길이는 돌린 뒤의 초),
    lowpass = 높은 대역을 깎는 문턱 Hz, level = 이 초의 창으로 잰 세기를 고르게 편다(치고 사그라드는 녹음을 이어지는 울림으로)."""
    if "rate" in opt:
        a = np.interp(np.arange(0, len(a) - 1, opt["rate"]), np.arange(len(a)), a).astype(np.float32)
    if "lowpass" in opt:
        f = np.fft.rfftfreq(len(a), 1 / SR)
        g = 1 / (1 + (f / opt["lowpass"]) ** 4) ** 0.5
        a = np.fft.irfft(np.fft.rfft(a) * g, len(a)).astype(np.float32)
    if "level" in opt:
        w = int(SR * opt["level"])
        c = np.concatenate([[0.0], np.cumsum(a.astype(np.float64) ** 2)])  # 움직이는 평균은 누적 합으로(창이 길다)
        lo, hi = np.maximum(np.arange(len(a)) - w // 2, 0), np.minimum(np.arange(len(a)) + w // 2, len(a))
        env = np.sqrt(np.maximum(c[hi] - c[lo], 0.0) / (hi - lo))
        a = (a / np.maximum(env, env.max() * 10 ** (-40 / 20))).astype(np.float32)
    return a


def make_amb(folder, name, spec):
    beds = []
    for key, member, start, span, xf, gain, *more in spec["bed"]:
        a = bed_shape(decode(src_path(folder, key, member), 1), more[0] if more else {})
        if start is None:
            unit = loop_of(a, 0.0, len(a) / SR - xf, xf)
            layer = np.tile(unit, int(span))
        elif start == "once":
            # 고리가 아닌 녹음을 한 번 얹는다: `span`초 자리에, 앞뒤를 `xf`초 줄여(첫 바탕보다 길면 자른다).
            layer = np.zeros(len(beds[0]))
            i = int(SR * span)
            n = min(len(a), len(layer) - i)
            layer[i:i + n] = fade_edges(a[:n], xf, xf)
        else:
            layer = loop_of(a, start, span if span else len(beds[0]) / SR, xf)
        if beds and len(layer) != len(beds[0]):
            sys.exit(f"{name}: 겹의 길이가 다르다({len(layer) / SR:.2f}초 ↔ {len(beds[0]) / SR:.2f}초)")
        # 겹마다 K 가중 수준을 같게 맞춘 뒤 표의 dB.
        beds.append(layer * 10 ** ((-30.0 - k_level(layer) + gain) / 20))
    mix = np.sum(beds, axis=0)
    n = len(mix)
    # 느린 부풂(고리 길이를 주기로 — 이음매가 그대로 이어진다): (주기의 배수, dB, 위상).
    if spec.get("swell"):
        t = np.arange(n) / n
        mix = mix * 10 ** (sum(d * np.sin(2 * np.pi * k * t + ph) for k, d, ph in spec["swell"]) / 20)
    bed_rms = rms(mix)
    for at, key, member, peak_db, *more in spec["at"]:
        opt = more[0] if more else {}
        s = decode(src_path(folder, key, member), 1)
        if "cut" in opt:
            s = s[int(SR * opt["cut"][0]):int(SR * opt["cut"][1])]
        if "rate" in opt:
            # 빨리 돌려 음을 올린다(테이프처럼 — 길이도 준다).
            s = np.interp(np.arange(0, len(s) - 1, opt["rate"]), np.arange(len(s)), s).astype(np.float32)
        if "lowpass" in opt:
            # 멀리서 오는 소리: 높은 대역을 깎는다(주파수 영역에서 부드럽게 — 문턱 위로 옥타브마다 12dB).
            f = np.fft.rfftfreq(len(s), 1 / SR)
            g = 1 / (1 + (f / opt["lowpass"]) ** 4) ** 0.5
            s = np.fft.irfft(np.fft.rfft(s) * g, len(s)).astype(np.float32)
        s = trim_silence(s, -45.0)
        s = fade_edges(s, 0.004, min(0.25, len(s) / SR / 3)) * (bed_rms * 10 ** (peak_db / 20) / np.abs(s).max())
        i = int(SR * at)
        if i + len(s) > n:
            sys.exit(f"{name}: {at}초의 조각이 고리 끝을 넘는다")
        mix[i:i + len(s)] += s
    # 드문 봉우리는 누르지 않는다 — 봉우리에서 멈춘다.
    mix = mix * min(10 ** ((AMB_LUFS - lufs_of(mix)) / 20), PEAK / np.abs(mix).max())
    encode(name, mix, ENC_AMB, " + ".join(dict.fromkeys(SOURCES[k]["author"] for k, *_ in spec["bed"])
                                          | dict.fromkeys(SOURCES[k]["author"] for _, k, *_ in spec["at"])))


def sfx_target():
    """효과음이 맞추는 크기 — 옛 맞힘 소리 둘의 `k_loud` 평균."""
    return float(np.mean([k_loud(decode(os.path.join(SFX_OUT, f), 1)) for f in SFX_REF]))


def sfx_cut(folder, cut):
    """변형 하나의 표본(크기를 맞추기 전)과 이름표. 변형은
    (출처, 파일, 시작 초, 끝 초 | None, 끝을 줄이는 초[, 덧 dict]) — 덧: `rev` = 거꾸로 돌린다(0318 — 알아들리는 말을 "뜻 모를 말"로),
      `max` = 첫 어택부터 이 초까지만(긴 울림을 자리에 맞게 — 끝 줄임은 그 안에서),
      `lim` = 리미터가 누르는 가장 깊은 값(dB, 기본 `SFX_LIMIT_DB` — 0319: 조용히 낼 발소리 · 딸깍은 어택을 누르지 않게 1dB),
    또는 ("mix", [(변형, 늦춤 초, dB), …]) — 변형 여럿을 겹친다(0318 — 쇠가 부서지는 한 방 위에 쏟아지는 사슬)."""
    if cut[0] == "mix":
        layers = []
        for sub, delay, gain_db in cut[1]:
            a, label = sfx_cut(folder, sub)
            layers.append((np.r_[np.zeros(int(SR * delay)), a] * 10 ** (gain_db / 20), label))
        n = max(len(a) for a, _ in layers)
        mix = np.sum([np.pad(a, (0, n - len(a))) for a, _ in layers], axis=0)
        return mix, " + ".join(label for _, label in layers)
    key, member, start, end, tail = cut[:5]
    opts = cut[5] if len(cut) > 5 else {}
    a = decode(src_path(folder, key, member), 1)
    a = a[int(SR * start):int(SR * end) if end else None]
    if opts.get("rev"):
        a = a[::-1].copy()
    # 첫 어택부터(앞 구간의 꼬리 · 빈 곳을 버린다), 뒤의 빈 곳은 자른다.
    env = np.abs(a)
    a = a[max(int(np.argmax(env > env.max() * 0.2)) - int(SR * 0.003), 0):]
    a = trim_silence(a, -50.0, 0.01)
    if opts.get("max"):
        a = a[:int(SR * opts["max"])]
    a = fade_edges(a, 0.002, min(tail, len(a) / SR / 2))
    rev = " 거꾸로" if opts.get("rev") else ""
    return a, f"{SOURCES[key]['author']} — {member} {start}~{end or '끝'}초{rev}"


def floor_db(folder, cut):
    """변형의 원본 바닥(조용한 10%의 20ms RMS, dBFS). 옛 광학 녹음(USC)의 '쉬' 잡음이 크기를 맞춘 뒤 어디에 오는지 보려고(0318) —
    처음부터 끝까지 이어지는 녹음(바람 · 울림)이면 바닥이 아니라 소리 자체를 잰다."""
    if cut[0] == "mix":
        return max(floor_db(folder, sub) for sub, _, _ in cut[1])
    a = decode(src_path(folder, cut[0], cut[1]), 1)
    w = int(SR * 0.02)
    n = len(a) // w
    r = 20 * np.log10(np.sqrt((a[:n * w].reshape(n, w) ** 2).mean(axis=1)) + 1e-12)
    return float(np.percentile(r, 10))


def make_sfx(folder, name, cuts):
    target = sfx_target()
    clips = []
    for cut in cuts:
        a, label = sfx_cut(folder, cut)
        lim = cut[5].get("lim", SFX_LIMIT_DB) if cut[0] != "mix" and len(cut) > 5 else SFX_LIMIT_DB
        # 크기: 가장 큰 50ms를 기준에. 봉우리가 뾰족한 소리(얼음 · 금)는 리미터로 6dB까지만 누르고 거기서 멈춘다.
        g = min(10 ** ((target - k_loud(a)) / 20), PEAK / np.abs(a).max() * 10 ** (lim / 20))
        a, note = limit(a * g)
        # 원본의 바닥이 이 크기에서 어디에 오나(원본 바닥 + 올린 만큼).
        note += f" · 바닥 {floor_db(folder, cut) + db(g):.0f}dBFS"
        clips.append((a, note, label))
    # 한 이름의 변형들은 같은 크기로(가장 작은 것에 — 번갈아 날 때 하나만 튀지 않게).
    common = min(k_loud(a) for a, _, _ in clips)
    for i, (a, note, label) in enumerate(clips):
        a = a * 10 ** ((common - k_loud(a)) / 20)
        encode(f"{name}_{i}", a, ENC_SFX, label, SFX_OUT)
        print(f"  {name}_{i}: 가장 큰 50ms {k_loud(a):.1f}dB(기준 {target:.1f}) · {note}")


def build(folder, only=()):
    pick = lambda name: not only or name in only  # noqa: E731
    for name, key, member, loop in MUSIC:
        if pick(name):
            make_music(folder, name, key, member, loop)
    for name, key, member, max_s, tail in STINGS:
        if pick(name):
            make_sting(folder, name, key, member, max_s, tail)
    for name, spec in AMB.items():
        if pick(name):
            make_amb(folder, name, spec)
    for name, cuts in SFX.items():
        if pick(name):
            make_sfx(folder, name, cuts)


def names():
    return [m[0] for m in MUSIC] + [s[0] for s in STINGS] + list(AMB) + list(SFX)


def sfx_files():
    return [f"{n}_{i}" for n, cuts in SFX.items() for i in range(len(cuts))]


def report():
    """형식마다의 크기를 예산과 견준다. 표에 없는 파일이 남아 있으면 알린다."""
    stray = sorted(set(os.path.splitext(os.path.basename(p))[0] for p in glob.glob(os.path.join(OUT, "*"))) - set(names()))
    if stray:
        sys.exit(f"표에 없는 파일: {stray}")
    over = False
    for ext in ("ogg", "mp3"):
        size = lambda group: sum(os.path.getsize(os.path.join(OUT, f"{n}.{ext}")) for n in group) / 1e6  # noqa: E731
        amb, music = size(AMB), size([m[0] for m in MUSIC] + [s[0] for s in STINGS])
        over |= amb > BUDGET["amb"] or music > BUDGET["music"]
        print(f"{ext}: 환경음 {amb:.2f}MB(상한 {BUDGET['amb']}) · 곡 {music:.2f}MB(상한 {BUDGET['music']}) · 합 {amb + music:.2f}MB"
              + (f"(네이티브 상한 {BUDGET['native']} — 남은 {BUDGET['native'] - amb - music:.2f}MB)" if ext == "ogg" else ""))
        over |= ext == "ogg" and amb + music > BUDGET["native"]
    # 효과음: 표의 것 + 옛 WAV(`SFX_LEGACY`)만. 둘 다 바이너리에 든다(웹은 mp3가 wasm에).
    have = set(os.path.splitext(os.path.basename(p))[0] for p in glob.glob(os.path.join(SFX_OUT, "*")))
    stray = sorted(have - set(sfx_files()) - set(SFX_LEGACY))
    if stray:
        sys.exit(f"표에 없는 효과음: {stray}")
    for ext in ("ogg", "mp3"):
        sfx = sum(os.path.getsize(os.path.join(SFX_OUT, f"{n}.{ext}")) for n in sfx_files()) / 1e6
        over |= sfx > BUDGET["sfx"]
        print(f"{ext}: 효과음 {sfx:.2f}MB(상한 {BUDGET['sfx']}) — {len(sfx_files())}개")
    first = os.path.getsize(os.path.join(OUT, "title.mp3")) / 1e6
    print(f"웹의 첫 받기에 더해지는 것: 타이틀 곡 {first:.2f}MB(타이틀이 뜬 뒤에 따로 받는다 — 0295 상한 +3MB)")
    if over:
        sys.exit("예산을 넘었다")


if __name__ == "__main__":
    step, args = (sys.argv[1], sys.argv[2:]) if len(sys.argv) > 1 else ("", [])
    if np is None and step != "report":
        sys.exit("numpy가 없다(python3 -m pip install numpy)")
    if step == "check":
        check(set(args))
    elif step == "fetch":
        if args and args[0] not in SOURCES:
            fetch(args[0], set(args[1:]))
        else:
            fetch(VENDOR, set(args))
    elif step == "build":
        folder = args[0] if args and os.path.isdir(args[0]) else VENDOR
        only = set(args[1:] if args and os.path.isdir(args[0]) else args)
        unknown = only - set(names())
        if unknown:
            sys.exit(f"표에 없는 이름: {sorted(unknown)}")
        build(folder, only)
    elif step == "report":
        report()
    else:
        sys.exit(__doc__)
