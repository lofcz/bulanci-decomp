# Extended Bulánci — co zbývá

Jen otevřené věci; hotové se odsud mažou a popisují v [CHANGELOG.md](CHANGELOG.md).
Plán a zásady: [PLAN.md](PLAN.md).

| úkol (kdy) | stav |
|---|---|
| **Převést všechno z OpenBulánků do Rustu a sjednotit s kolegovým `open_bulanci`** (30. 12.) | E0 a E1 hotové; z E2 hotové velké mapy, místa zrodu, teleporty a postavy z editoru. Dál: E2 zbytek (níž), E3 menu a statistika, E4 zbytek |
| **E2: animované objekty z editoru** (`animace`, `palety`) (30. 12.) | v Rustu se zatím nekreslí (do bajtkódu nejdou) |
| **E2: přesné mnohoúhelníkové překážky a šablony zón** (`prekazky`, `sablony`) (30. 12.) | zatím platí schody z bajtkódu |
| **E2: editor map v klientovi** (desktop i prohlížeč) (30. 12.) | zápis `.eap` je připravený (`eap/write.rs`) |
| **Postavy z editoru: co jádro neumí** (30. 12.) | chování stojí / táhne k hráči, nestřílí, víc než 4, přibývání, vlastní místa zrodu, vlastní barva RGB, smrt a duch; probrat s kolegou, jestli do jádra přidat |
| **Zóny s boty: bitová maska** (30. 12.) | probrat s kolegou: u slotů 32–39 vychází přes `wrapping_shl` stejný bit jako u hráčů 1–3 (`levels.rs`, `update_actor`) — je to tak i v originále? |
| **Síť postavit na kolegově novém netcodu** (30. 12.) | čeká, kolega ho pushne 31. 12. / 1. 1.; do té doby síť neměnit |
| **Push do `lofcz/bulanci-decomp`** (30. 12.) | hráč potvrdil 30. 12.: „až dokončíš práci, pushni to na ten jeho github a vypni počítač, ale … než to pushneš, opravdu ověř funkčnost“; do vlastní větve `extended-bulanci`, ne do `master` |
| **Kolíbání v kolizním obdélníku** (30. 12.) | probrat s kolegou: originál ho do kolizí započítává, jeho simulace ne |
| **Nahrávky chůze a střelby do testu** (30. 12.) | najít semínko rozestavění (nebo rozestavit ručně) |
