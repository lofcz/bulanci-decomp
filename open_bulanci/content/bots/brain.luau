local tactics = require("tactics")
local chooseWeapon = require("weapons")

return {
    character = require("characters"),
    purchase = require("economy"),
    goals = require("goals"),
    decide = function(bot, world, memory)
        return tactics(bot, world, memory, chooseWeapon)
    end,
}
