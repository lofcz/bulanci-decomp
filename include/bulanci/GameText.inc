GAME_TEXT(Empty, L"")
GAME_TEXT(OutOfMemory, L"Nelze alokovat paměť (potřebuje se %d bajtů).")
GAME_TEXT(ApiError, L"Systémová (API) chyba: %s")
GAME_TEXT(DirectXError, L"%s chyba: %s")
GAME_TEXT(ClassNotFound, L"Nenalezeny informace pro vytvoření objektu.")
GAME_TEXT(InterfaceNotFound, L"Nenalezen interface potřebný pro přístup k objektu.")
GAME_TEXT(OperationCancelled, L"Operace byla zrušena.")
GAME_TEXT(FileError, L"Chyba #%d na souboru %s: %s")
GAME_TEXT(ResourceNotFound, L"Nenalezen zdroj %08x.")
GAME_TEXT(InvalidTime, L"Byl specifikován neplatný čas.")
GAME_TEXT(RegistryError, L"Chyba přístupu k registrovému klíči %s: %s")
GAME_TEXT(InvalidFileFormat, L"Neplatný formát souboru.")
GAME_TEXT(DuplicateResourceIds, L"Duplicitní identifikátory zdrojů.")
GAME_TEXT(CannotAddItem, L"Nelze přidat položku do kolekce.")
GAME_TEXT(NullPointer, L"Specifikován neplatný (NULL) ukazatel.")
GAME_TEXT(InvalidJpeg, L"JPEG obrázek je zničen.")
GAME_TEXT(EventQueueFull, L"Vstupní fronta událostí je plná.")
GAME_TEXT(ResourceFileNotFound, L"Nebyl nalezen zdrojový soubor.")
GAME_TEXT(RegistrationFailed, L"Nelze registrovat položku.")
GAME_TEXT(UnregistrationFailed, L"Nelze odregistrovat položku.")
GAME_TEXT(CatastrophicFailure, L"Katastrofické selhání neznámého typu.")
GAME_TEXT(DirectDraw, L"DirectDraw")
GAME_TEXT(DirectSound, L"DirectSound")
GAME_TEXT(DirectPlay, L"DirectPlay")
GAME_TEXT(QueueUnderflow, L"Došlo k podtečení dat v zásobníku nebo ve frontě.")
GAME_TEXT(QueueOverflow, L"Došlo k přetečení dat v zásobníku nebo ve frontě.")
GAME_TEXT(InvalidIndex, L"Neplatný index v seznamu položek.")

#define GAME_JOIN_REJECTED L"\001Připojení ke hře bylo odmítnuto,\n\001protože "

GAME_TEXT(PlayerLeft, L"Někdo z hráčů opustil hru.")
GAME_TEXT(GameAlreadyRunning, GAME_JOIN_REJECTED L"tato hra již běží.")
GAME_TEXT(Ok, L"Ok")
GAME_TEXT(Cancel, L"Zrušit")
GAME_TEXT(EnterAddress,
    L"\001Zadejte název nebo IP adresu počítače.\n"
    L"Nezadá-li se nic, bude se počítač hledat.")
GAME_TEXT(StartingSearch, L"Inicializuje se hledání...")
GAME_TEXT(Connect, L"Připojit")
GAME_TEXT(GameLabel, L"Hru:")
GAME_TEXT(CreateGame, L"Vytvořit")
GAME_TEXT(JoinGame, L"Připojit se")
GAME_TEXT(TotalPlayers, L"Počet hráčů celkem:")
GAME_TEXT(OnePlayer, L"1 hráč")
GAME_TEXT(TwoPlayers, L"2 hráči")
GAME_TEXT(ThreePlayers, L"3 hráči")
GAME_TEXT(FourPlayers, L"4 hráči")
GAME_TEXT(LocalPlayers, L"Na tomto počítači:")
GAME_TEXT(ConnectionType, L"Způsob připojení:")
GAME_TEXT(TcpIp, L"TCP/IP protokol")
GAME_TEXT(Ipx, L"IPX protokol")
GAME_TEXT(DirectCable, L"Přímé propojení kabelem")
GAME_TEXT(Modem, L"Modem")
GAME_TEXT(Next, L"Dále")

GAME_TEXT(Controls, L"Ovládání")
GAME_TEXT(GameTypeLabel, L"Typ hry:")
GAME_TEXT(GameType, L"Typ hry")
GAME_TEXT(Levels, L"Levely:")
GAME_TEXT(Chat, L"Chat:")
GAME_TEXT(Start, L"Start")
GAME_TEXT(NameInUse, L"Jméno \"%s\" je již použito.")
GAME_TEXT(HitLimitRule, L"Kdo %d-krát zasáhne soupeře, vyhrál.")
GAME_TEXT(TimeLimitRule, L"Hra končí po %d vteřinách.")
GAME_TEXT(ControlLabels, L"Vlevo:\nVpravo:\nNahoru:\nDolu:\nStřílení:\nZměna zbraně:")
GAME_TEXT(HitMode, L"na zásahy")
GAME_TEXT(TimeMode, L"na čas")
GAME_TEXT(HitLimit, L"Počet zásahů k výhře:")
GAME_TEXT(TimeLimit, L"Délka hry ve vteřinách:")
GAME_TEXT(WaitingForPlayers, L"Čekám na zbytek hráčů...")
GAME_TEXT(SearchingForGames, L"Hledám hry...")
GAME_TEXT(Connecting, L"Připojuji se...")

GAME_TEXT(LeftArrow, L"šipka vlevo")
GAME_TEXT(RightArrow, L"šipka vpravo")
GAME_TEXT(UpArrow, L"šipka nahoru")
GAME_TEXT(DownArrow, L"šipka dolů")
GAME_TEXT(Spacebar, L"mezerník")
GAME_TEXT(NumPad1, L"Num 1")
GAME_TEXT(NumPad0, L"Num 0")
GAME_TEXT(NumPad4, L"Num 4")
GAME_TEXT(NumPad5, L"Num 5")
GAME_TEXT(NumPad6, L"Num 6")
GAME_TEXT(NumPad8, L"Num 8")

GAME_TEXT(LoadingLevel, L"Načítá se level...")
GAME_TEXT(AboutGame,
    L"    Cílem projektu Bulánci bylo vytvořit hru, která by ukázala možnosti výroby\n"
    L"a šíření nezávislých her v prostředí internetu. Tato hra je distribuována zcela\n"
    L"zdarma. Můžete ji libovolně kopírovat, šířit, zasílat přátelům či nabízet ke\n"
    L"stažení.\n\n"
    L"    Hra Bulánci Vám také dává možnost vytvořit si své vlastní levely\n"
    L"prostřednictvím editoru nebo si stáhnout levely jiných hráčů z internetu.\n"
    L"Podrobné informace o hře, odkazy na klany či oficiální přídavky ke stažení\n"
    L"najdete na adrese www.bulanci.cz.\n\n\n"
    L"    Děkujeme Vám za Vaši přízeň\n\n\n\n"
    L"                                                       SleepTeam Labs")
GAME_TEXT(ManagingDirector, L"Radek Matějka\nmanaging director")
GAME_TEXT(MarketingManager, L"Lubor Kopecký\nmarketing manager")
GAME_TEXT(CreativeManager, L"Jaroslav Wagner\ncreative manager")
GAME_TEXT(BusinessManager, L"Kamila Hurníková\nbusiness manager")
GAME_TEXT(EndGame, L"Konec hry")
GAME_TEXT(GamePaused, L"Hra je pozastavena")
GAME_TEXT(Pause, L"Pozastav")
GAME_TEXT(Resume, L"Pokračuj")
GAME_TEXT(Settings, L"Nastavení")
GAME_TEXT(TooManyLocalPlayers, GAME_JOIN_REJECTED L"je na tomto počítači příliš mnoho hráčů.")
GAME_TEXT(NoCommonLevels, GAME_JOIN_REJECTED L"nejsou žádné společné levely.")

#undef GAME_JOIN_REJECTED

GAME_TEXT(PauseLabel, L"Pauza")
GAME_TEXT(KillsFormat, L"Zabil: %dx")
GAME_TEXT(VolumeBalance, L"Vyvážení: %d%% hudby a %d%% efektů")
#if BULANCI_RELEASE >= 182
GAME_TEXT(Version, L"Verze: 1.82")
#else
GAME_TEXT(Version, L"Verze: 1.80")
#endif
GAME_TEXT(LifeLimit, L"Počet životů:")
GAME_TEXT(LivesMode, L"na životy")
GAME_TEXT(LifeLimitRule, L"Kdo bude %d-krát zabit, skončil.")
GAME_TEXT(DeathsFormat, L"Mrtev: %dx")

GAME_TEXT(Blank, L"")
GAME_TEXT(DirectInputError, L"Nelze inicializovat DirectInput.")
GAME_TEXT(Rank, L"Pořadí")
GAME_TEXT(Level, L"Level")
GAME_TEXT(Name, L"Jméno")
GAME_TEXT(Kills, L"Zabil")
GAME_TEXT(Deaths, L"Mrtev")
GAME_TEXT(Difference, L"Rozdíl")
GAME_TEXT(StartPrompt, L"Hra je vytvořena, stiskněte Start...")
GAME_TEXT(Training, L"1 hráč (trénink)")
GAME_TEXT(WeaponMode, L"Mód zbraní:")
GAME_TEXT(ShotgunOnly, L"pouze brokovnice")
GAME_TEXT(AllWeapons, L"všechny zbraně")

GAME_TEXT(Buy, L"Koupit")
GAME_TEXT(InvalidSerial, L"Serial number is invalid for this name.")
GAME_TEXT(TimeExpired, L"Time is up. If you like this game, buy it !")
GAME_TEXT(RegistrationOk, L"exit reg ok")
GAME_TEXT(RegistrationRejected, L"exit reg bad")
GAME_TEXT(Download, L"Download")

GAME_TEXT(TrainingEnglish, L"1 player - training")
GAME_TEXT(WeaponModeEnglish, L"Weapon mode:")
GAME_TEXT(ShotgunOnlyEnglish, L"shotgun only")
GAME_TEXT(AllWeaponsEnglish, L"all weapons")
GAME_TEXT(BuyEnglish, L"Buy")
GAME_TEXT(InvalidSerialEnglish, L"Serial number is invalid for this name.")
GAME_TEXT(TrialExpiredEnglish,
    L"Your free trial period of Combat Pillows has expired. If you'd\n"
    L"like to continue playing, please register it!\n\n"
    L"When you register, you will receive your unique serial number,\n"
    L"which will turn your trial version into a full unlimited game.\n"
    L"You will also become eligible for our professional support,\n"
    L"and for access to secret online area at CombatPillows.com\n"
    L"which will let you download several exclusive add-ons for\n"
    L"the game secret levels, movies, and more. All our registered\n"
    L"customers always receive substantial discounts on any one\n"
    L"of their additional purchases.\n\n"
    L"To register Combat Pillows please click the \"BUY\" button now,\n"
    L"or visit www.iwannaplay.com for more information.")

#define GAME_ABOUT(details) \
    L"Additional game levels and movies can be downloaded from www.iwannaplay.com, where\n" \
    L"you can also find detailed information about the game, some useful advice and a FAQ section,\n" \
    L"and where, at the same time, you can download a number of interesting wallpapers, skins,\n" \
    L"screensavers and other continuously developed bonus items by clicking on button \"Download\".\n\n" \
    details \
    L"\n\nThank you for playing Combat Pillows!\n\n" \
    L"Combat Pillows has been developed and published by SleepTeam Labs, Czech Republic.\n" \
    L"Copyright (C) 1999-2002 by SleepTeam Labs. All Rights Reserved.\n" \
    L"Distributed exclusively by www.iwannaplay.com"

GAME_TEXT(AboutRegisteredEnglish,
    GAME_ABOUT(
        L"By registering you will get the full version of the game together with related support but also\n"
        L"the access to a secret section of http://www.iwannaplay.com/cp/cp.html, which can be entered by clicking\n"
        L"on the button \"Secret\" that appeared in the menu at the bottom of the page. In this section\n"
        L"you can download exclusive additions to the game: e.g. secret levels, movies and much more."))
GAME_TEXT(AboutTrialEnglish,
    GAME_ABOUT(
        L"This is a fully functional unregistered version of Combat Pillows with no expiration. You may\n"
        L"start the game 15 times without registering to evaluate the software. If you use the software\n"
        L"beyond the trial period of 15 games, you must register it.\n\n"
        L"By registering you will get the full version of the game together with professional support but\n"
        L"also the access to a secret section of www.CombatPillows.com which will allow you to download\n"
        L"exclusive additions to the game: e.g. secret levels, movies and much more. Apart from that you\n"
        L"will be entitled to a substantial discount when you purchase any of our future games plus you'll\n"
        L"enjoy a number of other benefits. To purchase Combat Pillows please click the \"Buy\" button,\n"
        L"or visit our web site at www.CombatPillows.com for more information."))

#undef GAME_ABOUT

GAME_TEXT(DownloadEnglish, L"Download")
