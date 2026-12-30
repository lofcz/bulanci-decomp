# Extended Bulánci — co je hotové

## 30. 12. 2026 — Založení

* Vlastní klon `lofcz/bulanci-decomp` na větvi `extended-bulanci` (bez vazby na `master`).
* Plán a zásady v [PLAN.md](PLAN.md).

## 30. 12. 2026 — E0: kolegova simulace přehraje nahrávky originálu

Test `open_bulanci/core/tests/extended_orig_recordings.rs` pustí kolegovu simulaci
(`EngineSimulation` + `LevelRuntime`, úroveň Vybíjená) po 1 ms, stisky kláves dá přesně
v milisekundě, kdy je dostal originál, a porovná polohy, skóre, smrti a oživení s našimi
nahrávkami originálu 1.80 (`orig_hit`, `orig_hit2` ze Sledovače; převádí je
`extended/tools/orig_to_fixture.py`, časy od začátku odpočtu zbraní, semínka 7733 a 7713).

* **`orig_hit`: 178 ze 178 změn polohy sedí** (nanejvýš 2 ms dřív, protože oba časy jsou
  ořezané na celé ms, a nejvýš 20 ms později, protože originál hlásí změnu až při kreslení).
  P1 zastřelí P2 v 3 988 ms, P2 se oživí v 6 709 ms; brokovnice (402, 407) v 15 000,
  kulomet (205, 348) ve 20 000, raketomet (139, 163) ve 25 000 — totéž co náš engine.
* **`orig_hit2`: 34 ze 34**; mina (204, 351), raketomet (7, 373), sebrání miny, výbuch,
  smrt P1 v 16 864 (originál 16 865), oživení, smrt P2 raketou v 26 050 (originál 26 056).
* Kolega má v simulaci i „číslo navíc“ od kurzoru z menu (`prepare_level_start`,
  `cursor_track_ended`), které jsme 30. 12. našli v JS verzi.
* **Závěr:** jádro hry se nepřepisuje, kolegova simulace je stejně věrná jako naše.
* **Rozdíl k probrání s kolegou:** originál posouvá při chůzi **kolizní obdélník**
  o boční kolíbání (`origin_x/y` v nahrávce se mění o ±3 px a kolizní obdélník je
  k němu relativní). V kolegově simulaci se kolíbá jen kresba (`Player::body_origin`),
  `hitbox_with` kolíbání nezapočítává. Test proto porovnává obdélník **s kolíbáním**;
  v těchto dvou nahrávkách to na srážky ani zásahy vliv nemá.
* Nahrávky chůze a střelby (`orig_walk*`, `orig_fire*`) mají náhodné rozestavění
  s neznámým semínkem, do testu zatím nejdou.

## 30. 12. 2026 — E1: velké mapy, kamera a rozdělená obrazovka

Převedeno z JS verze (fáze 44, 45, 49d–f).

* **Kamera** (`client/src/arena/camera.rs`): když úroveň nastaví svět větší než
  800 × 515 (`arena_w`, `arena_h` — kolegova simulace to uměla už předtím), drží každého
  hráče u klávesnice uprostřed jeho pohledu a u kraje světa se zastaví. Jeden hráč má celou
  arénu, dva půlky vedle sebe, tři a čtyři čtvrtiny; mezi pohledy je tmavá čára 2 px.
  Dojíždí kriticky tlumenou pružinou (0,12 s, dosazené jako v JS), po skoku nad 260 px
  (oživení, teleport) se přenese hned. Jede podle času úrovně, takže při pauze stojí.
  V tréninku sleduje jen prvního hráče, v záznamu všechny lidské hráče.
* **Kreslení hřiště** (`arena/playfield.rs`): ořez podle rozměru světa místo pevných
  800 × 515 a kreslení přes pohledy kamery. Mapy velikosti obrazovky se kreslí přesně jako
  dřív (stejná cesta, žádný posun).
* Ověřeno snímky z wgpu bez okna (`gpu/extended_scenarios.rs`) a testy kamery.

## 30. 12. 2026 — E2 (začátek): mapy z našeho editoru

* **Rozšíření `.eap`** (`core/src/eap/extension.rs`): čte položku třídy 9001 (`OBX1` +
  délka + JSON) a z ní svět velké mapy (`svet`: `w`, `h`, `spawny`), teleporty a postavy.
  Rozšíření jde s úrovní ke všem hráčům (`CommunityLevel::extension`). Úroveň bez
  rozšíření se posílá a hashuje bajt po bajtu stejně jako dřív (rozšíření se připojí za
  bajtkód jako `JSON, délka, "OBX1"`, kolegův test identity úrovní dál platí).
* **Velké pozadí** (třída 9002, nově `image::LARGE_JPEG`): u velké mapy se místo
  zmenšeného náhledu 800 × 515 kreslí plné pozadí světa. Originální hra dál vidí náhled.
* **Rozměr světa a místa zrodu** se nastaví při nahrání úrovně před `Initialize`
  (`EngineSimulation::prepare_large_world`): hráči stojí na místech zrodu z editoru
  v pořadí, další kolo o 70 px vpravo; místo zrodu je pod nohama (kotva o 31 px výš).
* Zkouška: `velka_mapa_test.eap` z editoru JS verze (2400 × 1545, 4 místa zrodu) jde
  hrát v Rustu s kamerou i rozdělenou obrazovkou; test `core/tests/extended_maps.rs`
  hlídá svět, pozadí, místa zrodu a to, že originální komunitní mapy zůstanou 800 × 515.
* **Teleporty z editoru** (`teleporty`) se převedou na kousek skriptu Luau za přeloženým
  bajtkódem a jedou přes kolegovy zóny (`define_trace_area`) a `teleport_player_to`, přesně
  jako teleporty ve „V zajetí 8-bitu“ podle kolegova zdrojáku: pošle se Bulánek, který je
  **celým tělem** ve čtverci (i neviditelný), přistane **10 px od levého horního rohu** cíle,
  jen když je cíl volný, cíle se zkoušejí v náhodném pořadí (při dvou cílech `rand(0, 10) >= 5`
  jako v originále). Tím se nahrazují dvě dosazené věci z JS verze (spouštění patním bodem
  a přistání do středu). Cíl „místo“ je bod pod nohama. Čtverec „jen cíl“ nikoho neposílá.
  Po přistání ve dvoucestném teleportu Bulánka nic nepošle zpátky.
* **Postavy z editoru** (`npc`) se vloží po hráčích, jako „Exitus“ vkládá upíry: předvolba
  zombíci = upíři z „Exitu“ (`insert_vampires`), ostatní postavy = protivníci z originálu
  (`insert_opponent`) s nejbližší z osmi barev originálu, se zbraní a tempem (40–200 %
  hráče), jeden zásah, dokud stačí čtyři místa pro protivníky. Postava s „používá teleporty“
  pustí boty i do čtverců teleportů.
* **Zápis `.eap`** (`core/src/eap/write.rs`): stejný formát, jaký čte `Archive`; zatím pro
  testy, později pro editor map.
* Ověřeno: `core/tests/extended_maps.rs` (svět, pozadí, místa zrodu, přenos po síti, teleporty
  — přistání, místo, jen cíl —, postavy, boti a teleporty, komunitní mapy originálu beze
  změny) a snímky z klienta bez okna.

## 30. 12. 2026 — Ověření před předáním kolegovi

Na Windows 10 s rustc 1.100.0 (stejná verze jako v kolegově CI), kroky podle
`.github/workflows/open-bulanci.yml`:

* `cargo build --locked --workspace` bez chyb a varování.
* `cargo test --locked --workspace --all-targets --no-fail-fast`: vše prošlo kromě síťových
  testů, které padají náhodně (pokaždé jiné) i na čistém kolegově `master` bez našich změn.
  Puštěné po jednom (`--test-threads=1`) projdou všechny: klient 39, server 12 + 102.
* Srovnání vykreslení s originálem (`-p bulanci_client --lib --test guard_reference --test
  training_reference -- --ignored`): 85 z 86. Jediný neúspěšný
  (`tied_round_returns_to_the_lobby_and_the_next_round_replays_as_a_spectator`, krok zpět
  v záznamu) padá stejně i na čistém `master`; čísla se mezi běhy mění, jde o časování na
  Windows (CI ho pouští na Linuxu).
* **Stejný obraz jako kolegova verze:** 39 snímků po 600 tikách (6 vestavěných úrovní × 1 a
  2 hráči × 2 semínka a 15 komunitních map) je bajt po bajtu shodných se sestavením
  z `master`. Záznamy `.obr` se liší jen tím, že nesou jiný otisk simulace (`SIMULATION_ID`
  se počítá ze zdrojáků jádra), takže se staré a nové sestavení po síti nepotkají.
* `--verify-replay`: 45 záznamů ověřeno, z toho 6 na mapách z editoru (velká mapa
  a ukázka s postavami a teleporty, 1–3 hráči, 1800 tiků).
* Skripty úrovní (`--test level_scripts -- --include-ignored` s přeloženými skripty
  16 komunitních map z `asm_to_luau.py`): 26 z 26 (na Windows s `PYTHONUTF8=1`).
* Prohlížeč (wasm) se tu sestavit nedal: chybí `clang` z WASI SDK, který si
  `web/build_wasm.py` stahuje. Naše změny nemají nic závislého na platformě; ověří to CI
  kolegova repa u pull requestu.

## 30. 12. 2026 — Předáno na GitHub

* Hráč potvrdil push („až dokončíš práci, pushni to na ten jeho github …, ale … než to
  pushneš, opravdu ověř funkčnost“). Po ověření výše je práce ve větvi **`extended-bulanci`**
  v `lofcz/bulanci-decomp`; kolegův `master` zůstal beze změny. Pull request až po domluvě
  s kolegou.

