#include "CDSStaticTexts.h"
#include <stdlib.h>

const wchar_t* gameEmptyString = L"";
const wchar_t* gameLineBreak = L"\r\n";

static const wchar_t* textTable[] = {
    L"",
    L"Nelze alokovat paměť (potřebuje se %d bajtů).",
    L"Systémová (API) chyba: %s",
    L"%s chyba: %s",
    L"Nenalezeny informace pro vytvoření objektu.",
    L"Nenalezen interface potřebný pro přístup k objektu.",
    L"Operace byla zrušena.",
    L"Chyba #%d na souboru %s: %s",
    L"Nenalezen zdroj %08x.",
    L"Byl specifikován neplatný čas.",
    L"Chyba přístupu k registrovému klíči %s: %s",
    L"Neplatný formát souboru.",
    L"Duplicitní identifikátory zdrojů.",
    L"Nelze přidat položku do kolekce.",
    L"Specifikován neplatný (NULL) ukazatel.",
    L"JPEG obrázek je zničen.",
    L"Vstupní fronta událostí je plná.",
    L"Nebyl nalezen zdrojový soubor.",
    L"Nelze registrovat položku.",
    L"Nelze odregistrovat položku.",
    L"Katastrofické selhání neznámého typu.",
    L"DirectDraw",
    L"DirectSound",
    L"DirectPlay",
    L"Došlo k podtečení dat v zásobníku nebo ve frontě.",
    L"Došlo k přetečení dat v zásobníku nebo ve frontě.",
    L"Neplatný index v seznamu položek.",
    L"Někdo z hráčů opustil hru.",
    L"\001Připojení ke hře bylo odmítnuto,\n\001protože tato hra již běží.",
    L"Ok",
    L"Zrušit",
    L"\001Zadejte název nebo IP adresu počítače.\nNezadá-li se nic, bude se počítač hledat.",
    L"Inicializuje se hledání...",
    L"Připojit",
    L"Hru:",
    L"Vytvořit",
    L"Připojit se",
    L"Počet hráčů celkem:",
    L"1 hráč",
    L"2 hráči",
    L"3 hráči",
    L"4 hráči",
    L"Na tomto počítači:",
    L"Způsob připojení:",
    L"TCP/IP protokol",
    L"IPX protokol",
    L"Přímé propojení kabelem",
    L"Modem",
    L"Dále",
    L"Ovládání",
    L"Typ hry:",
    L"Typ hry",
    L"Levely:",
    L"Chat:",
    L"Start",
    L"Jméno \"%s\" je již použito.",
    L"Kdo %d-krát zasáhne soupeře, vyhrál.",
    L"Hra končí po %d vteřinách.",
    L"Vlevo:\nVpravo:\nNahoru:\nDolu:\nStřílení:\nZměna zbraně:",
    L"na zásahy",
    L"na čas",
    L"Počet zásahů k výhře:",
    L"Délka hry ve vteřinách:",
    L"Čekám na zbytek hráčů...",
    L"Hledám hry...",
    L"Připojuji se...",
    L"šipka vlevo",
    L"šipka vpravo",
    L"šipka nahoru",
    L"šipka dolů",
    L"mezerník",
    L"Num 1",
    L"Num 0",
    L"Num 4",
    L"Num 5",
    L"Num 6",
    L"Num 8",
    L"Načítá se level...",
    L"    Cílem projektu Bulánci bylo vytvořit hru, která by ukázala možnosti výroby\na šíření "
    L"nezávislých her v prostředí internetu. Tato hra je distribuována zcela\nzdarma. Můžete ji "
    L"libovolně kopírovat, šířit, zasílat přátelům či nabízet ke\nstažení.\n\n    Hra Bulánci Vám "
    L"také dává možnost vytvořit si své vlastní levely\nprostřednictvím editoru nebo si stáhnout "
    L"levely jiných hráčů z internetu.\nPodrobné informace o hře, odkazy na klany či oficiální "
    L"přídavky ke stažení\nnajdete na adrese www.bulanci.cz.\n\n\n    Děkujeme Vám za Vaši přízeň\n\n\n\n "
    L"                                                      SleepTeam Labs",
    L"Radek Matějka\nmanaging director",
    L"Lubor Kopecký\nmarketing manager",
    L"Jaroslav Wagner\ncreative manager",
    L"Kamila Hurníková\nbusiness manager",
    L"Konec hry",
    L"Hra je pozastavena",
    L"Pozastav",
    L"Pokračuj",
    L"Nastavení",
    L"\001Připojení ke hře bylo odmítnuto,\n\001protože je na tomto počítači příliš mnoho hráčů.",
    L"\001Připojení ke hře bylo odmítnuto,\n\001protože nejsou žádné společné levely.",
    L"Pauza",
    L"Zabil: %dx",
    L"Vyvážení: %d%% hudby a %d%% efektů",
    L"Verze: 1.80",
    L"Počet životů:",
    L"na životy",
    L"Kdo bude %d-krát zabit, skončil.",
    L"Mrtev: %dx",
    L"",
    L"Nelze inicializovat DirectInput.",
    L"Pořadí",
    L"Level",
    L"Jméno",
    L"Zabil",
    L"Mrtev",
    L"Rozdíl",
    L"Hra je vytvořena, stiskněte Start...",
    L"1 hráč (trénink)",
    L"Mód zbraní:",
    L"pouze brokovnice",
    L"všechny zbraně",
    L"Koupit",
    L"Serial number is invalid for this name.",
    L"Time is up. If you like this game, buy it !",
    L"exit reg ok",
    L"exit reg bad",
    L"Download",
    L"1 player - training",
    L"Weapon mode:",
    L"shotgun only",
    L"all weapons",
    L"Buy",
    L"Serial number is invalid for this name.",
    L"Your free trial period of Combat Pillows has expired. If you'd\nlike to continue playing, "
    L"please register it!\n\nWhen you register, you will receive your unique serial number,\nwhich "
    L"will turn your trial version into a full unlimited game.\nYou will also become eligible for "
    L"our professional support,\nand for access to secret online area at CombatPillows.com\nwhich "
    L"will let you download several exclusive add-ons for\nthe game secret levels, movies, and "
    L"more. All our registered\ncustomers always receive substantial discounts on any one\nof their "
    L"additional purchases.\n\nTo register Combat Pillows please click the \"BUY\" button now,\nor "
    L"visit www.iwannaplay.com for more information.",
    L"Additional game levels and movies can be downloaded from www.iwannaplay.com, where\nyou can "
    L"also find detailed information about the game, some useful advice and a FAQ section,\nand "
    L"where, at the same time, you can download a number of interesting wallpapers, "
    L"skins,\nscreensavers and other continuously developed bonus items by clicking on button "
    L"\"Download\".\n\nBy registering you will get the full version of the game together with related "
    L"support but also\nthe access to a secret section of http://www.iwannaplay.com/cp/cp.html, "
    L"which can be entered by clicking\non the button \"Secret\" that appeared in the menu at the "
    L"bottom of the page. In this section\nyou can download exclusive additions to the game: e.g. "
    L"secret levels, movies and much more.\n\nThank you for playing Combat Pillows!\n\nCombat Pillows "
    L"has been developed and published by SleepTeam Labs, Czech Republic.\nCopyright (C) 1999-2002 "
    L"by SleepTeam Labs. All Rights Reserved.\nDistributed exclusively by www.iwannaplay.com",
    L"Additional game levels and movies can be downloaded from www.iwannaplay.com, where\nyou can "
    L"also find detailed information about the game, some useful advice and a FAQ section,\nand "
    L"where, at the same time, you can download a number of interesting wallpapers, "
    L"skins,\nscreensavers and other continuously developed bonus items by clicking on button "
    L"\"Download\".\n\nThis is a fully functional unregistered version of Combat Pillows with no "
    L"expiration. You may\nstart the game 15 times without registering to evaluate the software. "
    L"If you use the software\nbeyond the trial period of 15 games, you must register it.\n\nBy "
    L"registering you will get the full version of the game together with professional support "
    L"but\nalso the access to a secret section of www.CombatPillows.com which will allow you to "
    L"download\nexclusive additions to the game: e.g. secret levels, movies and much more. Apart "
    L"from that you\nwill be entitled to a substantial discount when you purchase any of our "
    L"future games plus you'll\nenjoy a number of other benefits. To purchase Combat Pillows "
    L"please click the \"Buy\" button,\nor visit our web site at www.CombatPillows.com for more "
    L"information.\n\nThank you for playing Combat Pillows!\n\nCombat Pillows has been developed and "
    L"published by SleepTeam Labs, Czech Republic.\nCopyright (C) 1999-2002 by SleepTeam Labs. All "
    L"Rights Reserved.\nDistributed exclusively by www.iwannaplay.com",
    L"Download",
};

STATIC_ASSERT(_countof(textTable) == GameText::Count);

CDSStaticTexts gameTexts(textTable, GameText::Count);
