local engine = require("@engine")

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "34CC43A7-83E3-4552-8DD8-2FF457F06808")
    engine.set_global(0, "Tunel")
    return 0
end

function Initialize()
    engine.load_preface(100001)
    engine.set_music(100003, 0)
    engine.set_insert_mode(0)
    engine.insert_view(engine.create_image(0, 0, 100002))
    engine.insert_view(engine.create_obstacle(460, 301, 797, 320))
    engine.insert_view(engine.create_obstacle(0, 302, 289, 321))
    engine.insert_view(engine.create_obstacle(440, 309, 466, 374))
    engine.insert_view(engine.create_obstacle(443, 132, 456, 209))
    engine.insert_view(engine.create_obstacle(294, 135, 312, 178))
    engine.insert_view(engine.create_obstacle(284, 177, 313, 374))
    engine.insert_view(engine.create_obstacle(443, 207, 800, 309))
    engine.insert_view(engine.create_obstacle(0, 207, 307, 309))
    engine.set_insert_mode(2)
    engine.insert_view(engine.create_image(583, 0, 100007))
    engine.insert_view(engine.create_image(0, 219, 100006))
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 88, 100004), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 262, 100005), 0))
    engine.set_insert_mode(0)
    engine.insert_bulanci()
    return 0
end

function Shutdown()
    return 0
end

function ImageNotify(slot, marker)
    return 0
end

function Hit(victim, attacker, direction)
    return 0
end

function HitSuccess(attacker, victim)
    return 0
end

function Timer(index)
    return 0
end

function EnterZone(zoneId, actorSlot)
    return 0
end

function LeaveZone(zoneId, actorSlot)
    return 0
end

function Receive(stream)
    return 0
end

function Start()
    return 0
end
