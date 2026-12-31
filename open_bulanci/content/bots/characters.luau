local function character(name, aggression, patience, teamwork, utility, mobility, preference)
    return {
        name = name,
        aggression = aggression,
        patience = patience,
        teamwork = teamwork,
        utility = utility,
        mobility = mobility,
        preference = preference,
    }
end

local roster = {
    character("entry", 91, 23, 71, 72, 90, weapon.Shotgun),
    character("anchor", 31, 95, 78, 64, 46, weapon.MachineGun),
    character("scout", 69, 51, 41, 52, 98, weapon.Pistol),
    character("support", 43, 74, 96, 95, 58, weapon.MachineGun),
    character("sharpshooter", 28, 91, 56, 49, 50, weapon.Sniper),
    character("grenadier", 77, 42, 87, 100, 65, weapon.Rocket),
}

local function choose(name, roll)
    if name == "" then
        return roster[roll % #roster + 1]
    end
    for _, role in ipairs(roster) do
        if role.name == name then
            return role
        end
    end
    error("unrecognized bot character " .. name)
end

local function interpolate(skill, novice, veteran, expert)
    if skill <= 400 then
        return novice + math.floor((veteran - novice) * (skill - 100) / 300)
    end
    return veteran + math.floor((expert - veteran) * (skill - 400) / 100)
end

return function(name, skill, roll)
    local role = choose(name, roll)
    local function grade(low, high, peak)
        return interpolate(skill, low, high, peak)
    end
    local bot = table.clone(role)
    bot.level = skill
    bot.aim = grade(24, 78, 98)
    bot.hearing = grade(29, 81, 97)
    bot.attention = grade(30, 78, 100)
    bot.reaction = grade(33, 17, 10)
    bot.tracking = grade(14, 7, 4)
    bot.lead = grade(32, 79, 96)
    bot.recoil = grade(12, 72, 95)
    bot.jump = math.floor(bot.mobility * grade(19, 84, 100) / 100)
    bot.burst = grade(6, 4, 3)
    bot.anchor = math.floor((2 * bot.patience + bot.teamwork + 100 - bot.aggression) / 4)
    bot.scout = math.floor((2 * bot.mobility + bot.aggression + bot.attention + 100 - bot.teamwork) / 5)
    return table.freeze(bot)
end
