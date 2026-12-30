local engine = require("@engine")
local BACKGROUND, DEPTH, FOREGROUND = 0, 1, 2
local PLAY_ON_SHOW, REPEAT = 1, 2

function Describe(language)
    engine.set_global(1, 2)
    engine.set_global(2, "6A080067-362A-478d-B9EC-68F54424001B")
    engine.set_global(0, language == 1 and "Vybíjená" or "Dj Slaughter")
    return 0
end

local function block(left, top, right, bottom)
    engine.insert_view(engine.create_obstacle(left, top, right, bottom))
end

function Initialize()
    engine.load_preface(65847)
    engine.set_music(65861, 0)

    engine.set_insert_mode(BACKGROUND)
    engine.insert_view(engine.create_image(0, 0, 65846))
    engine.insert_view(engine.create_anim(448, 81, PLAY_ON_SHOW + REPEAT, {65752}))
    engine.insert_view(engine.create_anim(463, 63, PLAY_ON_SHOW + REPEAT, {65753}))

    engine.set_insert_mode(FOREGROUND)
    block(0, 0, 800, 160)
    block(0, 160, 40, 233)
    block(0, 233, 20, 310)
    block(670, 160, 800, 180)
    block(760, 180, 800, 300)
    block(775, 300, 800, 365)

    engine.set_insert_mode(DEPTH)
    engine.insert_bulanci()
    engine.set_insert_mode(FOREGROUND)
    engine.insert_view(engine.create_image(0, 0, 65557))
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
