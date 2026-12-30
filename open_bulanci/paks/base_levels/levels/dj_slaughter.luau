local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, REPEAT = 1, 2
local DANCE_FLOOR, SPOTLIGHT_MASK = 65846, 65557
local TURNTABLE, DJ = 65752, 65753
local TITLE_CARD, MUSIC = 65847, 65861

local TITLE, VERSION, GUID = 0, 1, 2
local CZECH = 1

function Describe(language)
    engine.set_global(VERSION, 2)
    engine.set_global(GUID, "6A080067-362A-478d-B9EC-68F54424001B")
    engine.set_global(TITLE, language == CZECH and "Vybíjená" or "Dj Slaughter")
    return 0
end

local function block(left, top, right, bottom)
    engine.insert_view(engine.create_obstacle(left, top, right, bottom))
end

local function loopOnStage(x, y, track)
    local animation = engine.create_anim(x, y, PLAY_ON_SHOW + REPEAT, {track})
    engine.insert_view(animation)
end

local function encloseDanceFloor()
    local leftWall, rightWall = 0, 800
    local stageBottom = 160
    block(leftWall, 0, rightWall, stageBottom)

    block(leftWall, stageBottom, 40, 233)
    block(leftWall, 233, 20, 310)

    block(670, stageBottom, rightWall, 180)
    block(760, 180, rightWall, 300)
    block(775, 300, rightWall, 365)
end

function Initialize()
    engine.load_preface(TITLE_CARD)
    engine.set_music(MUSIC, 0)

    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, DANCE_FLOOR))
    loopOnStage(448, 81, TURNTABLE)
    loopOnStage(463, 63, DJ)

    engine.set_insert_mode(FOREGROUND)
    encloseDanceFloor()

    engine.set_insert_mode(DEPTH)
    engine.insert_bulanci()
    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(0, 0, SPOTLIGHT_MASK))
    return 0
end

local function ignore()
    return 0
end

Shutdown = ignore
ImageNotify = ignore
Hit = ignore
HitSuccess = ignore
Timer = ignore
EnterZone = ignore
LeaveZone = ignore
Receive = ignore
Start = ignore
