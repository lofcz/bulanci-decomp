"""Převede nahrávku originálu (orig_*.json ze Sledovače) na jednoduchý textový záznam pro testy.

Řádky výstupu (časy v ms simulace = ms záznamu − T0, kde T0 je začátek odpočtu zbraní):
  seed <n>
  t0 <ms záznamu>
  key <ms> <hráč> <up|down|left|right|fire|switch> <1=stisk|0=puštění>
  pos <ms> <hráč> <x> <y>          levý horní roh kolizního obdélníku 51×37 ve světě
  alive <ms> <hráč> <0|1>
  score <ms> <hráč> <zabití> <smrti>

Použití: python -I orig_to_fixture.py <orig_*.json> <seed> <T0 ms> <výstup.txt>
"""
import json
import sys

KLAVESY = {
    # hráč 1: E S D F, A střelba, Q přepnutí
    0x45: (0, 'up'), 0x53: (0, 'left'), 0x44: (0, 'down'), 0x46: (0, 'right'),
    0x41: (0, 'fire'), 0x51: (0, 'switch'),
    # hráč 2: numerická 8 4 5 6, 0 střelba, 1 přepnutí
    0x68: (1, 'up'), 0x64: (1, 'left'), 0x65: (1, 'down'), 0x66: (1, 'right'),
    0x60: (1, 'fire'), 0x61: (1, 'switch'),
}


def main(cesta, seed, t0, vystup):
    d = json.load(open(cesta, encoding='utf-8'))
    seed, t0 = int(seed), int(t0)
    radky = [f'seed {seed}', f't0 {t0}']
    for _i, t_us, msg, vk, _lp in d['keys']:
        if vk not in KLAVESY or msg not in (0x100, 0x101):
            continue
        hrac, akce = KLAVESY[vk]
        radky.append(f'key {t_us // 1000 - t0} {hrac} {akce} {1 if msg == 0x100 else 0}')
    posledni = {}
    for r in d['records']:
        t, slot = r[0] // 1000 - t0, r[1]
        # Starší nahrávky (orig_walk) nemají posun ořezu; je tam nula.
        dx, dy = (r[18], r[19]) if len(r) > 19 else (0, 0)
        x = r[2] + dx + r[4]
        y = r[3] + dy + r[5]
        stav = {'pos': (x, y), 'alive': r[8], 'score': (r[9], r[10])}
        pred = posledni.get(slot, {})
        if pred.get('pos') != stav['pos']:
            radky.append(f'pos {t} {slot} {x} {y}')
        if pred.get('alive') != stav['alive']:
            radky.append(f'alive {t} {slot} {stav["alive"]}')
        if pred.get('score') != stav['score']:
            radky.append(f'score {t} {slot} {r[9]} {r[10]}')
        posledni[slot] = stav
    open(vystup, 'w', encoding='utf-8', newline='\n').write('\n'.join(radky) + '\n')
    print(vystup, len(radky), 'řádků')


if __name__ == '__main__':
    main(*sys.argv[1:])
