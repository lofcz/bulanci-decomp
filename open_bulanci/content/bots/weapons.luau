local weights = {
    { weapon.Shotgun, { 0, 149, 115, 123, 165, 64, 190, 0 } },
    { weapon.MachineGun, { 0, 82, 125, 102, 280, 100, 440, 77, 535, 30 } },
    { weapon.Sniper, { 0, 0, 205, 0, 270, 61, 425, 93, 825, 137, sniperRange, 108 } },
    { weapon.Rocket, { 0, 0, 156, 0, 205, 84, 400, 77, 485, 54 } },
    { weapon.Explosive, { 0, 0, 182, 0, 220, 91, 386, 87, 430, 52 } },
    { weapon.Flash, { 0, 0, 180, 0, 240, 76, 385, 81, 430, 46 } },
    { weapon.Smoke, { 0, 0, 172, 0, 218, 90, 405, 94, 430, 35 } },
    { weapon.Pistol, { 0, 61, 160, 62, 285, 58, 440, 22, 535, 8 } },
}

local function weight(range, curve)
    for i = 3, #curve, 2 do
        if range <= curve[i] then
            local span = curve[i] - curve[i - 2]
            local delta = curve[i + 1] - curve[i - 1]
            return curve[i - 1] + math.floor(delta * (range - curve[i - 2]) / span)
        end
    end
    return 0
end

local function priority(bot, world, gun, score)
    if score <= 0 then
        return 0
    end
    if world.guard and gun ~= weapon.Pistol and gun ~= weapon.Shotgun and gun ~= weapon.MachineGun then
        return 0
    end
    if gun == weapon.Pistol then
        if world.royale and world.distance > 155 + bot.aggression * 2 + 36 * world.stage then
            return 0
        end
    elseif gun == weapon.Sniper then
        if world.airborne or world.advancing or world.urgent and world.distance < 380 then
            return 0
        end
    elseif gun == weapon.Shotgun then
        score += math.floor(bot.aggression / 8)
    elseif gun ~= weapon.MachineGun then
        if world.airborne then
            return 0
        end
        local familiarity = bot.utility - world.roll
        if gun == weapon.Smoke then
            if world.competitive or world.health >= 65 or familiarity < 32 then
                return 0
            end
        elseif gun == weapon.Flash then
            if world.competitive or familiarity < 53 then
                return 0
            end
        elseif gun == weapon.Explosive and familiarity < 39 then
            return 0
        end
        score += math.floor(familiarity / 2)
    end
    if gun == bot.preference then
        score += 12
    end
    if gun == world.holding then
        score += 7
    end
    return score
end

return function(bot, world)
    local best, value = nil, 0
    for _, curve in ipairs(weights) do
        local gun = curve[1]
        if world.ammo[gun] ~= 0 then
            local score = priority(bot, world, gun, weight(world.distance, curve[2]))
            if score > value then
                best, value = gun, score
            end
        end
    end
    return best
end
