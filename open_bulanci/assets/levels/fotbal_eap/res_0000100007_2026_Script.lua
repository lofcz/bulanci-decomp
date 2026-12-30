local engine = require("@engine")

function Describe(language)
    engine.set_global(1, 1000)
    engine.set_global(2, "C53FADA7-B403-4BEE-9E34-7A3DCA3D078A")
    engine.set_global(0, "Fotbal")
    return 0
end

function Initialize()
    engine.load_preface(100001)
    engine.set_music(100003, 0)
    engine.set_insert_mode(0)
    engine.insert_view(engine.create_image(0, 0, 100002))
    engine.insert_view(engine.create_obstacle(556, 0, 800, 93))
    engine.insert_view(engine.create_obstacle(0, 0, 478, 93))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(701, 254, 739, 312), 1))
    engine.insert_view(engine.enable_fire_through(engine.create_obstacle(55, 247, 93, 304), 1))
    engine.set_insert_mode(2)
    engine.set_insert_mode(1)
    engine.insert_view(engine.set_order_axis(engine.create_image(557, 0, 100006), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(0, 0, 100006), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(235, 0, 100006), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(701, 254, 100005), 0))
    engine.insert_view(engine.set_order_axis(engine.create_image(55, 246, 100004), 0))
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
