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
