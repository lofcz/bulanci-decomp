return function(bot, shop)
    local utility = if shop.seat % 2 == 0 then weapon.Smoke else weapon.Flash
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
        if shop.seat == 4 and not shop.hasSniper and shop.allowed[weapon.Sniper] then
            return weapon.Sniper
        end
        return available(weapon.MachineGun) or available(weapon.Shotgun) or available(utility)
    end
    if shop.lowAmmo and shop.allowed[shop.primary] then
        return shop.primary
    end
    if shop.seat == 3 and shop.cash >= shop.price[weapon.Rocket] + shop.price[utility]
        and shop.allowed[weapon.Rocket] then
        return weapon.Rocket
    end
    if saving and shop.cash < shop.price[weapon.MachineGun] then
        return nil
    end
    if shop.ammo[utility] == 0 and shop.allowed[utility] then
        return utility
    end
    if bot.utility >= 45 and shop.ammo[weapon.Explosive] == 0 then
        return available(weapon.Explosive)
    end
    return nil
end
