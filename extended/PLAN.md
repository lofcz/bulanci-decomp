# Extended Bulánci — plán

Hráč (30. 12. 2026), po domluvě s kolegou (lofcz): *„použij jeho vychytávky a věci, které on
vybudoval a zakomponuj je do toho, co jsme udělali my. Cílem je to celé tak nějak jako sjednotit
a vytvořit Extended Bulánky.“* Cíl: **první freeware Bulánci v rozšířené verzi pro fanoušky**.

## Zásady

* **Webová verze OpenBulánci** (JavaScript, repo `marahejman/openbulanci`) zůstává, jak je.
  Je to zdroj, ze kterého se přebírá, ale dál se nevyvíjí.
* **Jedna hra, jeden kód v Rustu.** Kolegův `open_bulanci` už v Rustu je: věrná simulace
  originálu v 60 Hz, vykreslování přes wgpu, desktop, prohlížeč (wasm) i Android, síť (LAN,
  broker, relé, WebSockety), záznamy se zpětným ověřením, úrovně jako skripty Luau, mapy
  z `.eap`. Na tom se staví, nic z toho se nepřepisuje znovu.
* **Všechno naše, co jeho verze nemá, se převede do Rustu** a zapojí se do ní (seznam níže).
  Nic z naší práce se neztratí.
* **Co mají obě verze, rozhodne měření proti originálu.** Máme nahrávky originálu
  (`orig_hit`, `orig_hit2`, chůze a střelba) a jádro, které je přehraje přesně. Když se
  kolegova simulace od originálu někde liší a naše ne, přenese se náš poznatek do jeho kódu.
* **Síť:** kolega během 31. 12. / 1. 1. pushne nový netcode a ten se použije. Do té doby
  se síťové části nemění; po jeho pushi se větev přenese na jeho nový stav.
* **Git:** práce je na větvi **`extended-bulanci`** v `lofcz/bulanci-decomp`, bez zásahu do
  jeho `master`. **Na GitHub jde až hotové, ozkoušené a ověřené**, a i pak až po potvrzení
  hráče; do `master` se slučuje pull requestem, až to kolega projde.
* Data originálu: řídí se kolegovým repem (`orig/` je v něm se souhlasem autorů).
* Texty pro hráče, plán a seznam změn česky; kód se drží stylu kolegova repa.

## Co přinášíme my (a jeho verze nemá)

| věc | u nás | v Rustu |
|---|---|---|
| **Velké mapy** — svět větší než obrazovka, kamera za Bulánkem (plynulý dojezd, bez houpání), rozdělená obrazovka pro hráče u jedné klávesnice | fáze 44, 45, 49d–f | E1 |
| **Editor map** — objekty, mnohoúhelníkové zóny podle originálu, animace, NPC postavy, teleporty, velké mapy, zkušební Bulánek, uložení do `.eap` s rozšířením (třídy 9001/9002) | fáze 40–43, 50 | E2 |
| **Rozšíření `.eap`** (`OBX1` JSON: NPC, teleporty, rozměr světa; velké pozadí JPEG) — mapy z editoru musí jít hrát | `pack/rozsireni.js`, `zapis_eap.js` | E2 |
| **NPC postavy a zvířata** (zombíci, myš, zvířata v „Na dobrou noc“) jako prvky map z editoru | fáze 41, 42 | E2 |
| **Menu podle návrhu hráče**, jazyky s vlajkami, „o projektu“ | fáze 28, 29, 34, 47 | E3 |
| **Statistika s válci**, skóre = zabití − smrti, rekordy | fáze 39, 49 | E3 |
| **Trénink**: zvláštní předměty, žlutý náboj jen v tréninku | fáze 48, 48b | ověřit, co z toho už jeho verze má |
| **Poznatky z měření originálu** (jedno číslo náhody po rozestavění, začátek odpočtu zbraní, oživení, zóny objektů v1.80) | fáze 50 | E0 |
| **Nasazení na server hráče** (Docker + tunel Cloudflare) | `server/` | E5, až s novým netcodem a se souhlasem |

Co přinesl kolega (a my nemáme): věrná simulace v Rustu, síť s předpovědí a opravami,
záznamy `.obr` s ověřováním a posunem, Android, dotykové ovládání, offline web, chat,
bonusové klávesy F5–F8, Luau skripty úrovní, mody/paky, balíček `bulanci.dat`, testy v CI.

## Fáze

* **E0 — Základ a srovnání jader.** Sestavit a spustit jeho hru. Přehrát naše nahrávky
  originálu jeho simulací a porovnat polohy, smrti, oživení a zbraně. Kde se liší, přenést
  naše změřené poznatky. Výstup: test v `cargo test`, který nahrávky originálu kontroluje.
* **E1 — Velké mapy.** Rozměr světa z mapy (`SimTunables::arena_w/h`), kamera s plynulým
  dojezdem a vyrovnáním chůze, rozdělená obrazovka, HUD, hranice světa, zrod a umístění.
* **E2 — Mapy z editoru ve hře a editor.** Čtení našeho rozšíření `.eap` (NPC, teleporty,
  velké pozadí), pak editor map v klientovi (desktop i prohlížeč).
* **E3 — Menu a obrazovky.** Návrh menu, jazyky a vlajky, statistika s válci, rekordy.
* **E4 — Zbytek našich vychytávek** a doladění podle hráče.
* **E5 — Síť** na kolegově novém netcodu: velké mapy a mapy z editoru po síti, server
  hráče (jen se souhlasem, nic nerozbít).
* **E6 — Ověření a předání:** testy, hraní, pak pull request do `lofcz/bulanci-decomp`.
