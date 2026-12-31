local function commit(bot, world)
    if not world.royale or world.alert then
        return true
    end
    local courage = if world.armed then 4 else 1
    local comfort = 135 + courage * bot.aggression + 85 * world.stage
    return world.distance <= comfort or bot.aggression >= 73 and not world.urgent
end

local function maneuver(bot, world, gun)
    if world.urgent then
        return "advance"
    end
    local pressure = world.alert or world.health < 55
    local cautious = world.royale and (bot.aggression < 51 or not world.armed)
    if pressure or cautious or not gun or world.distance < 80 then
        return "cover"
    end
    if world.blocked and (gun == weapon.Sniper or gun == weapon.MachineGun or gun == weapon.Pistol) then
        return "peek"
    end
    if gun == weapon.Sniper then
        return "hold"
    end
    if not world.airborne and not world.enemyAirborne and world.distance > 150 then
        local patient = bot.patience > bot.aggression
        if world.height >= bodyHeight and (patient or world.duty == "anchor") then
            return "hold"
        end
        if world.height <= -bodyHeight then
            return if patient and not world.squad then "cover" else "flank"
        end
    end
    if world.squad and world.roll < bot.teamwork and world.distance > 150 then
        return if bot.patience > bot.aggression then "hold" else "flank"
    end
    if world.distance < 320 then
        return "strafe"
    end
    return "advance"
end

local function reset(bot, world, memory)
    memory.enemy = nil
    if world.urgent then
        return nil, "advance"
    end
    if world.flagApproach and not world.alert and world.duty ~= "anchor"
        and not world.airborne and world.roll < bot.utility then
        return weapon.Smoke, "screen"
    end
    if world.lastSeen and world.lastSeen < hz * 2 and world.ammo[weapon.Mine] > 0
        and not world.airborne and world.roll < bot.utility and world.health < 80 then
        return nil, "trap"
    end
    if world.lastSeen and world.lastSeen < hz and bot.patience >= 40 then
        local pause = math.floor(bot.patience * hz / 200)
        if world.lastSeen < pause then
            return nil, "watch"
        end
        return nil, "peek", memory.left
    end
    if world.report then
        local covering = world.duty == "anchor" or bot.patience >= 80 and world.holding == weapon.Sniper
        if covering or world.health < 40 then
            return nil, "watch"
        end
        if world.roll < bot.teamwork then
            return nil, "assist", world.id % 2 == 0
        end
        return nil, "watch"
    end
    return nil, "advance"
end

return function(bot, world, memory, chooseWeapon)
    if world.distance < 0 then
        return reset(bot, world, memory)
    end
    if world.guard then
        memory.enemy = nil
        local gun = if world.blocked then nil else chooseWeapon(bot, world)
        return gun, "advance"
    end
    if world.mineTarget then
        return weapon.Detonator, "advance"
    end
    local gun = commit(bot, world) and chooseWeapon(bot, world) or nil
    local action = maneuver(bot, world, gun)
    if action == "strafe" or action == "flank" or action == "peek" then
        if memory.enemy ~= world.enemy or world.tick >= memory.turnAt then
            memory.enemy = world.enemy
            memory.turnAt = world.tick + math.floor(hz * (50 + bot.patience) / 100)
            memory.left = world.roll < 50
        end
        return gun, action, memory.left
    end
    return gun, action
end
