local function need(bot, gun, ammo, healing, value)
    if ammo[gun] >= magazine[gun] then
        return healing
    end
    if ammo[gun] == 0 then
        value += 30
    end
    if gun == bot.preference then
        value += 60
    end
    return value + healing
end

return function(bot, ammo, health, armed, stage)
    local healing = math.min(100 - health, 20) * 5
    local gun = if armed then 45 else 120
    local equipment = math.floor(bot.utility / 2)
    local early = math.max(0, 4 - stage)
    local values = {
        [weapon.MachineGun] = need(bot, weapon.MachineGun, ammo, healing, gun + 20),
        [weapon.Shotgun] = need(bot, weapon.Shotgun, ammo, healing, gun + 25 - early * 5),
        [weapon.Sniper] = need(bot, weapon.Sniper, ammo, healing, gun - 40 + early * 10),
        [weapon.Rocket] = need(bot, weapon.Rocket, ammo, healing, gun - 15),
        [weapon.Explosive] = need(bot, weapon.Explosive, ammo, healing, equipment + 14),
        [weapon.Flash] = need(bot, weapon.Flash, ammo, healing, equipment),
        [weapon.Smoke] = need(bot, weapon.Smoke, ammo, healing, equipment + healing),
        [weapon.Mine] = need(bot, weapon.Mine, ammo, healing, math.floor(bot.patience / 3)),
    }
    local range = 160 + bot.aggression * 3 + healing
    if not armed or health < 72 then
        range = 1600
    end
    return values, range, math.floor(gun * 3 / 4) + healing
end
