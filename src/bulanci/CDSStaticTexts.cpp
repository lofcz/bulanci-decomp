#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

static const wchar_t* textTable[] = {
    L"",
    L"Nelze alokovat pam\u011b\u0165 (pot\u0159ebuje se %d bajt\u016f).",
    L"Syst\u00e9mov\u00e1 (API) chyba: %s",
    L"%s chyba: %s",
    L"Nenalezeny informace pro vytvo\u0159en\u00ed objektu.",
    L"Nenalezen interface pot\u0159ebn\u00fd pro p\u0159\u00edstup k objektu.",
    L"Operace byla zru\u0161ena.",
    L"Chyba #%d na souboru %s: %s",
    L"Nenalezen zdroj %08x.",
    L"Byl specifikov\u00e1n neplatn\u00fd \u010das.",
    L"Chyba p\u0159\u00edstupu k registrov\u00e9mu kl\u00ed\u010di %s: %s",
    L"Neplatn\u00fd form\u00e1t souboru.",
    L"Duplicitn\u00ed identifik\u00e1tory zdroj\u016f.",
    L"Nelze p\u0159idat polo\u017eku do kolekce.",
    L"Specifikov\u00e1n neplatn\u00fd (NULL) ukazatel.",
    L"JPEG obr\u00e1zek je zni\u010den.",
    L"Vstupn\u00ed fronta ud\u00e1lost\u00ed je pln\u00e1.",
    L"Nebyl nalezen zdrojov\u00fd soubor.",
    L"Nelze registrovat polo\u017eku.",
    L"Nelze odregistrovat polo\u017eku.",
    L"Katastrofick\u00e9 selh\u00e1n\u00ed nezn\u00e1m\u00e9ho typu.",
    L"DirectDraw",
    L"DirectSound",
    L"DirectPlay",
    L"Do\u0161lo k podte\u010den\u00ed dat v z\u00e1sobn\u00edku nebo ve front\u011b.",
    L"Do\u0161lo k p\u0159ete\u010den\u00ed dat v z\u00e1sobn\u00edku nebo ve front\u011b.",
    L"Neplatn\u00fd index v seznamu polo\u017eek.",
    L"N\u011bkdo z hr\u00e1\u010d\u016f opustil hru.",
    L"\001P\u0159ipojen\u00ed ke h\u0159e bylo odm\u00edtnuto,\n\001proto\u017ee tato hra ji\u017e b\u011b\u017e\u00ed.",
    L"Ok",
    L"Zru\u0161it",
    L"\001Zadejte n\u00e1zev nebo IP adresu po\u010d\u00edta\u010de.\nNezad\u00e1-li se nic, bude se po\u010d\u00edta\u010d hledat.",
    L"Inicializuje se hled\u00e1n\u00ed...",
    L"P\u0159ipojit",
    L"Hru:",
    L"Vytvo\u0159it",
    L"P\u0159ipojit se",
    L"Po\u010det hr\u00e1\u010d\u016f celkem:",
    L"1 hr\u00e1\u010d",
    L"2 hr\u00e1\u010di",
    L"3 hr\u00e1\u010di",
    L"4 hr\u00e1\u010di",
    L"Na tomto po\u010d\u00edta\u010di:",
    L"Zp\u016fsob p\u0159ipojen\u00ed:",
    L"TCP/IP protokol",
    L"IPX protokol",
    L"P\u0159\u00edm\u00e9 propojen\u00ed kabelem",
    L"Modem",
    L"D\u00e1le",
    L"Ovl\u00e1d\u00e1n\u00ed",
    L"Typ hry:",
    L"Typ hry",
    L"Levely:",
    L"Chat:",
    L"Start",
    L"Jm\u00e9no \"%s\" je ji\u017e pou\u017eito.",
    L"Kdo %d-kr\u00e1t zas\u00e1hne soupe\u0159e, vyhr\u00e1l.",
    L"Hra kon\u010d\u00ed po %d vte\u0159in\u00e1ch.",
    L"Vlevo:\nVpravo:\nNahoru:\nDolu:\nSt\u0159\u00edlen\u00ed:\nZm\u011bna zbran\u011b:",
    L"na z\u00e1sahy",
    L"na \u010das",
    L"Po\u010det z\u00e1sah\u016f k v\u00fdh\u0159e:",
    L"D\u00e9lka hry ve vte\u0159in\u00e1ch:",
    L"\u010cek\u00e1m na zbytek hr\u00e1\u010d\u016f...",
    L"Hled\u00e1m hry...",
    L"P\u0159ipojuji se...",
    L"\u0161ipka vlevo",
    L"\u0161ipka vpravo",
    L"\u0161ipka nahoru",
    L"\u0161ipka dol\u016f",
    L"mezern\u00edk",
    L"Num 1",
    L"Num 0",
    L"Num 4",
    L"Num 5",
    L"Num 6",
    L"Num 8",
    L"Na\u010d\u00edt\u00e1 se level...",
    L"    C\u00edlem projektu Bul\u00e1nci bylo vytvo\u0159it hru, kter\u00e1 by uk\u00e1zala mo\u017enosti v\u00fdroby\na \u0161\u00ed\u0159en\u00ed "
    L"nez\u00e1visl\u00fdch her v prost\u0159ed\u00ed internetu. Tato hra je distribuov\u00e1na zcela\nzdarma. M\u016f\u017eete ji "
    L"libovoln\u011b kop\u00edrovat, \u0161\u00ed\u0159it, zas\u00edlat p\u0159\u00e1tel\u016fm \u010di nab\u00edzet ke\nsta\u017een\u00ed.\n\n    Hra Bul\u00e1nci V\u00e1m "
    L"tak\u00e9 d\u00e1v\u00e1 mo\u017enost vytvo\u0159it si sv\u00e9 vlastn\u00ed levely\nprost\u0159ednictv\u00edm editoru nebo si st\u00e1hnout "
    L"levely jin\u00fdch hr\u00e1\u010d\u016f z internetu.\nPodrobn\u00e9 informace o h\u0159e, odkazy na klany \u010di ofici\u00e1ln\u00ed "
    L"p\u0159\u00eddavky ke sta\u017een\u00ed\nnajdete na adrese www.bulanci.cz.\n\n\n    D\u011bkujeme V\u00e1m za Va\u0161i p\u0159\u00edze\u0148\n\n\n\n "
    L"                                                      SleepTeam Labs",
    L"Radek Mat\u011bjka\nmanaging director",
    L"Lubor Kopeck\u00fd\nmarketing manager",
    L"Jaroslav Wagner\ncreative manager",
    L"Kamila Hurn\u00edkov\u00e1\nbusiness manager",
    L"Konec hry",
    L"Hra je pozastavena",
    L"Pozastav",
    L"Pokra\u010duj",
    L"Nastaven\u00ed",
    L"\001P\u0159ipojen\u00ed ke h\u0159e bylo odm\u00edtnuto,\n\001proto\u017ee je na tomto po\u010d\u00edta\u010di p\u0159\u00edli\u0161 mnoho hr\u00e1\u010d\u016f.",
    L"\001P\u0159ipojen\u00ed ke h\u0159e bylo odm\u00edtnuto,\n\001proto\u017ee nejsou \u017e\u00e1dn\u00e9 spole\u010dn\u00e9 levely.",
    L"Pauza",
    L"Zabil: %dx",
    L"Vyv\u00e1\u017een\u00ed: %d%% hudby a %d%% efekt\u016f",
    L"Verze: 1.80",
    L"Po\u010det \u017eivot\u016f:",
    L"na \u017eivoty",
    L"Kdo bude %d-kr\u00e1t zabit, skon\u010dil.",
    L"Mrtev: %dx",
    L"",
    L"Nelze inicializovat DirectInput.",
    L"Po\u0159ad\u00ed",
    L"Level",
    L"Jm\u00e9no",
    L"Zabil",
    L"Mrtev",
    L"Rozd\u00edl",
    L"Hra je vytvo\u0159ena, stiskn\u011bte Start...",
    L"1 hr\u00e1\u010d (tr\u00e9nink)",
    L"M\u00f3d zbran\u00ed:",
    L"pouze brokovnice",
    L"v\u0161echny zbran\u011b",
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

// !FUNC 0x0047c2f0 BEGIN
CDSStaticTexts gameTexts(textTable, sizeof(textTable) / sizeof(textTable[0]));
// !FUNC 0x0047c2f0 END

// !FUNC 0x0047e4b0 BEGIN
// Compiler-generated exit callback for gameTexts.
// !FUNC 0x0047e4b0 END

// !FUNC 0x0047c850 BEGIN
CDSClassRegistry textsInterface(8);
// !FUNC 0x0047c850 END

// !FUNC 0x0047e6b0 BEGIN
// Compiler-generated exit callback for textsInterface.
// !FUNC 0x0047e6b0 END

// !FUNC 0x0047c870 BEGIN
ClassRegEntry staticTextsClass(8, &DAT_004b7bfc, CDSStaticTexts::CreateObject);
// !FUNC 0x0047c870 END

// !FUNC 0x0047e6c0 BEGIN
// Compiler-generated exit callback for staticTextsClass.
// !FUNC 0x0047e6c0 END

// !FUNC 0x0047c8a0 BEGIN
CDSInterfaceLink staticTextsLink(&staticTextsClass, &textsInterface,
    CastClassInterface<CDSStaticTexts, IDSTexts>);
// !FUNC 0x0047c8a0 END

// !FUNC 0x0047e6d0 BEGIN
// Compiler-generated exit callback for staticTextsLink.
// !FUNC 0x0047e6d0 END

// !FUNC 0x00428870 BEGIN
/* 428870-428876 00006 */
CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &textsInterface;
}
// !FUNC 0x00428870 END

// !FUNC 0x00428880 BEGIN
/* 428880-428886 00006 */
ClassRegEntry* CDSStaticTexts::GetObjectClassTable() {
    return &staticTextsClass;
}
// !FUNC 0x00428880 END

// !FUNC 0x0042eeb0 BEGIN
/* 42EEB0-42EED7 00027 */
void* CDSStaticTexts::CreateObject() {
    return new CDSStaticTexts;
}
// !FUNC 0x0042eeb0 END

