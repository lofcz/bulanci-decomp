local function utilityFor(id)
    return if math.floor(id / 2) % 2 == 0 then weapon.Smoke else weapon.Flash
end

local function specialist(shop, gun)
    local best, highest = nil, -1
    for _, teammate in ipairs(shop.squad) do
        local bot = teammate.profile
        local score = 0
        if gun == weapon.Sniper then
            if teammate.primary or teammate.cash < shop.price[gun] then
                continue
            end
            score = bot.aim + bot.patience
        elseif gun == weapon.Rocket then
            if not teammate.primary or teammate.primary == weapon.Sniper then
                continue
            end
            local spare = teammate.cash - shop.price[utilityFor(teammate.id)]
            if teammate.lowAmmo then
                spare -= shop.price[teammate.primary]
            end
            if spare < shop.price[gun] then
                continue
            end
            score = bot.utility + bot.aggression
        elseif gun == weapon.Mine then
            if not teammate.primary or teammate.cash < shop.price[gun] then
                continue
            end
            score = bot.patience + bot.utility
        end
        if bot.preference == gun then
            score += 100
        end
        if score > highest then
            best, highest = teammate.id, score
        end
    end
    return best == shop.id
end

return function(bot, shop)
    local utility = utilityFor(shop.id)
    local function available(gun)
        return shop.allowed[gun] and gun or nil
    end
    if shop.pistolRound then
        return available(utility)
    end
    local saving = not shop.force and not shop.teamReady
    if not shop.primary then
        if saving then
            return nil
        end
        if not shop.equipped[weapon.Sniper] and shop.allowed[weapon.Sniper] and specialist(shop, weapon.Sniper) then
            return weapon.Sniper
        end
        if bot.preference == weapon.Shotgun and shop.allowed[weapon.Shotgun] then
            return weapon.Shotgun
        end
        return available(weapon.MachineGun) or available(weapon.Shotgun) or available(utility)
    end
    if shop.lowAmmo and shop.allowed[shop.primary] then
        return shop.primary
    end
    if saving and shop.cash < shop.price[weapon.MachineGun] then
        return nil
    end
    if not shop.equipped[weapon.Rocket] and shop.allowed[weapon.Rocket] and specialist(shop, weapon.Rocket) then
        return weapon.Rocket
    end
    if shop.ammo[utility] == 0 and shop.allowed[utility] then
        return utility
    end
    if bot.utility >= 45 and shop.ammo[weapon.Explosive] == 0 and shop.allowed[weapon.Explosive] then
        return weapon.Explosive
    end
    if not shop.equipped[weapon.Mine] and shop.allowed[weapon.Mine] and specialist(shop, weapon.Mine) then
        return weapon.Mine
    end
    return nil
end
