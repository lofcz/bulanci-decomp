use super::super::{content, rules::economy::price};
use super::*;
use mlua::{chunk::ChunkMode, Error, Function, Lua, Result, Table, VmState};
use std::cell::Cell;
use std::rc::Rc;

const MODULE_LOADER: &str = r#"
return function(modules)
    local loaded, loading = {}, {}
    return function(name)
        if loaded[name] then return loaded[name] end
        assert(type(name) == "string" and modules[name], "missing bot module")
        assert(not loading[name], "circular bot module")
        loading[name] = true
        local result = assert(modules[name](), "empty bot module")
        loaded[name], loading[name] = result, nil
        return result
    end
end
"#;

pub struct Program {
    lua: Lua,
    budget: Rc<Cell<u32>>,
    character: Function,
    purchase: Function,
    goals: Function,
    decide: Function,
    prices: Table,
}

#[derive(Default, Debug)]
pub(super) struct Character {
    pub name: String,
    pub skill: u16,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Action {
    #[default]
    Advance,
    Cover,
    Hold,
    Flank,
    Assist,
    Watch,
    Peek,
    Trap,
    Screen,
    Strafe,
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Order {
    pub weapon: Option<Weapon>,
    pub action: Action,
    pub left: bool,
}

pub(super) struct Agent {
    policy: Rc<Program>,
    pub style: Style,
    profile: Table,
    world: Table,
    ammo: Table,
    memory: Table,
    order: Order,
    seen: Option<perception::Subject>,
    health: i16,
    urgent: bool,
    advancing: bool,
    request: bool,
    duty: tactics::Duty,
    airborne: bool,
}

pub(super) fn explain(error: Error) -> anyhow::Error {
    anyhow::anyhow!("bot script failed: {error}")
}

impl Program {
    pub fn load() -> anyhow::Result<Self> {
        Self::from_sources(
            content::files("bots/")
                .into_iter()
                .filter(|path| path.ends_with(".luau"))
                .filter_map(|path| Some((path, content::read(path)?))),
        )
    }

    pub fn from_sources<'a>(
        sources: impl IntoIterator<Item = (&'a str, &'a [u8])>,
    ) -> anyhow::Result<Self> {
        Self::with_magazine(sources, crate::arena::combat::spawn_ammo())
    }

    pub(in crate::arena) fn with_magazine<'a>(
        sources: impl IntoIterator<Item = (&'a str, &'a [u8])>,
        ammo: [u8; 10],
    ) -> anyhow::Result<Self> {
        Self::compile(sources, ammo).map_err(explain)
    }

    fn compile<'a>(
        sources: impl IntoIterator<Item = (&'a str, &'a [u8])>,
        ammo: [u8; 10],
    ) -> Result<Self> {
        let lua = Lua::new();
        lua.set_memory_limit(8 << 20)?;
        let budget = Rc::new(Cell::new(25_000));
        let remaining = budget.clone();
        lua.set_interrupt(move |_| {
            let count = remaining.get();
            if count == 0 {
                return Err(Error::runtime("bot instruction budget exceeded"));
            }
            remaining.set(count - 1);
            Ok(VmState::Continue)
        });
        lua.sandbox(true)?;
        let env = lua.create_table()?;
        let modules = lua.create_table()?;
        let require: Function = lua.load(MODULE_LOADER).eval::<Function>()?.call(&modules)?;
        let globals = lua.globals();
        for name in ["assert", "error", "ipairs", "select", "tonumber", "type"] {
            env.raw_set(name, globals.get::<Function>(name)?)?;
        }
        for (library, allow) in [
            ("math", "abs ceil clamp floor max min round sign"),
            ("table", "clear clone create freeze insert move remove sort"),
        ] {
            let from = globals.get::<Table>(library)?;
            let restricted = lua.create_table()?;
            for name in allow.split_ascii_whitespace() {
                restricted.raw_set(name, from.get::<Function>(name)?)?;
            }
            restricted.set_readonly(true);
            env.raw_set(library, restricted)?;
        }
        let guns = lua.create_table()?;
        let prices = lua.create_table()?;
        let magazine = lua.create_table()?;
        for gun in Weapon::ALL {
            guns.raw_set(format!("{gun:?}"), gun as u8)?;
            prices.raw_set(gun as u8, price(gun))?;
            magazine.raw_set(gun as u8, ammo[gun as usize])?;
        }
        guns.set_readonly(true);
        prices.set_readonly(true);
        magazine.set_readonly(true);
        env.raw_set("magazine", magazine)?;
        env.raw_set("weapon", guns)?;
        env.raw_set("hz", HZ)?;
        env.raw_set("bodyHeight", HEIGHT)?;
        env.raw_set("sniperRange", crate::arena::combat::SNIPER_RANGE)?;
        env.raw_set("require", &require)?;
        env.set_readonly(true);
        let mut size = 0;
        for (path, code) in sources {
            let Some(name) = path
                .strip_prefix("bots/")
                .and_then(|s| s.strip_suffix(".luau"))
            else {
                return Err(Error::runtime(format!("invalid bot module {path}")));
            };
            size += code.len();
            if name.is_empty() || size > 1 << 20 || modules.contains_key(name)? {
                return Err(Error::runtime(format!(
                    "invalid, duplicate or oversized module {path}"
                )));
            }
            let module = lua
                .load(code)
                .set_mode(ChunkMode::Text)
                .set_name(path)
                .set_environment(env.clone())
                .into_function()?;
            modules.raw_set(name, module)?;
        }
        let ai: Table = require.call("brain")?;
        Ok(Self {
            lua,
            budget,
            character: ai.raw_get("character")?,
            purchase: ai.raw_get("purchase")?,
            goals: ai.raw_get("goals")?,
            decide: ai.raw_get("decide")?,
            prices,
        })
    }

    pub(super) fn spawn(
        self: &Rc<Self>,
        frame: &Frame,
        actor: &Actor,
        character: &Character,
    ) -> Result<Agent> {
        let identity = Style::identity(frame, actor);
        let skill = match character.skill {
            0 => 150 + identity.roll(1, 326) as u16,
            n @ 100..=500 => n,
            _ => {
                return Err(Error::runtime(
                    "skill must be 100 to 500, or 0 for mixed skill",
                ))
            }
        };
        self.budget.set(4_000);
        let profile: Table =
            self.character
                .call((character.name.as_str(), skill, identity.roll(2, 1 << 20)))?;
        profile.set_readonly(true);
        let trait_value = |name: &str, low: u32, high: u32| -> Result<u32> {
            let n = profile.raw_get::<u32>(name)?;
            if !(low..=high).contains(&n) {
                return Err(Error::runtime(format!(
                    "bot {name} must be {low} to {high}"
                )));
            }
            Ok(n)
        };
        let preference = |name: &str, fallback: &str| {
            trait_value(
                if profile.contains_key(name)? {
                    name
                } else {
                    fallback
                },
                0,
                100,
            )
        };
        let style = Style {
            seed: identity.seed ^ u32::from(frame.round).wrapping_mul(0x85ebca6b) ^ actor.spawned,
            skill: trait_value("aim", 0, 100)?,
            aggression: trait_value("aggression", 0, 100)?,
            hearing: trait_value("hearing", 0, 100)?,
            attention: trait_value("attention", 0, 100)?,
            reaction: trait_value("reaction", 1, HZ * 2)?,
            tracking: trait_value("tracking", 1, HZ)?,
            lead: trait_value("lead", 0, 100)?,
            recoil: trait_value("recoil", 0, 100)?,
            jump: trait_value("jump", 0, 100)?,
            burst: trait_value("burst", 1, 16)?,
            teamwork: trait_value("teamwork", 0, 100)?,
            patience: trait_value("patience", 0, 100)?,
            utility: trait_value("utility", 0, 100)?,
            anchor: preference("anchor", "patience")?,
            scout: preference("scout", "aggression")?,
            duty: tactics::Duty::Support,
        };
        let world = self.lua.create_table_with_capacity(0, 28)?;
        let ammo = self.lua.create_table_with_capacity(Weapon::ALL.len(), 1)?;
        world.raw_set("ammo", &ammo)?;
        world.raw_set("id", actor.id)?;
        world.raw_set("team", actor.team)?;
        world.raw_set("competitive", frame.mode == Mode::Competitive)?;
        world.raw_set("royale", frame.mode == Mode::BattleRoyale)?;
        Ok(Agent {
            policy: Rc::clone(self),
            profile,
            world,
            ammo,
            style,
            order: Order::default(),
            memory: self.lua.create_table()?,
            seen: None,
            health: 0,
            urgent: false,
            advancing: false,
            request: false,
            duty: tactics::Duty::Support,
            airborne: false,
        })
    }
}

impl Agent {
    pub(super) fn buy(
        &self,
        frame: &Frame,
        actor: &Actor,
        primary: Option<Weapon>,
        ready: bool,
        minds: &[Mind],
    ) -> Result<Option<Weapon>> {
        use super::super::rules::economy::can_buy;

        let shop = self.policy.lua.create_table()?;
        let allowed = self.policy.lua.create_table()?;
        for gun in Weapon::ALL {
            allowed.raw_set(gun as u8, can_buy(frame, actor, gun))?;
        }
        shop.raw_set("allowed", allowed)?;
        shop.raw_set("ammo", self.inventory(actor)?)?;
        shop.raw_set("price", &self.policy.prices)?;
        shop.raw_set(
            "pistolRound",
            frame.round == 1 || frame.round == frame.limit,
        )?;
        shop.raw_set(
            "force",
            frame.round + 1 == frame.limit
                || frame.scores[1 - actor.team as usize] + 1 >= frame.limit,
        )?;
        let equipped = self.policy.lua.create_table()?;
        let squad = self.policy.lua.create_table()?;
        let mut slot = 1;
        for (mate, mind) in frame.players.iter().zip(minds) {
            if !mate.alive() || !actor.allied(mate) {
                continue;
            }
            for gun in Weapon::ALL {
                if mate.ammo[gun as usize] != 0 {
                    equipped.raw_set(gun as u8, true)?;
                }
            }
            let Some(agent) = mind.agent.as_ref().filter(|_| mate.bot) else {
                continue;
            };
            let details = self.policy.lua.create_table()?;
            let held = economy::primary(mate);
            details.raw_set("id", mate.id)?;
            details.raw_set("cash", mate.cash)?;
            details.raw_set("primary", held.map(|gun| gun as u8))?;
            details.raw_set("lowAmmo", economy::depleted(mate, held))?;
            details.raw_set("profile", &agent.profile)?;
            squad.raw_set(slot, details)?;
            slot += 1;
        }
        shop.raw_set("equipped", equipped)?;
        shop.raw_set("squad", squad)?;
        shop.raw_set("id", actor.id)?;
        shop.raw_set("teamReady", ready)?;
        shop.raw_set("cash", actor.cash)?;
        shop.raw_set("primary", primary.map(|gun| gun as u8))?;
        shop.raw_set("lowAmmo", economy::depleted(actor, primary))?;
        self.policy.budget.set(4_000);
        let gun: Option<u8> = self.policy.purchase.call((&self.profile, shop))?;
        let purchase = weapon(gun)?;
        if purchase.is_some_and(|gun| !can_buy(frame, actor, gun)) {
            return Err(Error::runtime("bot requested an unavailable purchase"));
        }
        Ok(purchase)
    }
}

fn weapon(index: Option<u8>) -> Result<Option<Weapon>> {
    index
        .map(|i| {
            Weapon::ALL
                .get(i as usize)
                .copied()
                .ok_or_else(|| Error::runtime("invalid bot weapon"))
        })
        .transpose()
}

impl Agent {
    fn inventory(&self, actor: &Actor) -> Result<&Table> {
        for gun in Weapon::ALL {
            self.ammo.raw_set(gun as u8, actor.ammo[gun as usize])?;
        }
        Ok(&self.ammo)
    }

    pub(super) fn item_weights(&self, actor: &Actor, stage: u8) -> Result<goals::Weights> {
        self.policy.budget.set(4_000);
        let (values, range, unseen): (Table, u16, u16) = self.policy.goals.call((
            &self.profile,
            self.inventory(actor)?,
            actor.hp,
            tactics::gun(actor),
            stage,
        ))?;
        let mut item = [0; Weapon::ALL.len()];
        for gun in Weapon::ALL {
            item[gun as usize] = values.raw_get::<Option<u16>>(gun as u8)?.unwrap_or(0);
        }
        Ok(goals::Weights {
            item,
            range: i32::from(range),
            unseen,
        })
    }

    pub(super) fn plan(
        &mut self,
        frame: &Frame,
        actor: &Actor,
        target: Option<Contact>,
        alert: bool,
        request: bool,
        last_seen: Option<u32>,
    ) -> Result<Order> {
        let enemy = target.map(|t| t.subject);
        let urgent = tactics::urgent(frame, actor);
        let advancing = urgent && (actor.velocity.x != 0 || actor.velocity.y != 0);
        let loaded = self
            .order
            .weapon
            .is_none_or(|w| actor.ammo[w as usize] != 0);
        if self.seen == enemy
            && loaded
            && self.health == actor.hp
            && self.urgent == urgent
            && self.advancing == advancing
            && self.request == request
            && self.duty == self.style.duty
            && self.airborne == actor.motion.airborne()
            && !staggered(frame, actor, LOOK_INTERVAL)
        {
            return Ok(self.order);
        }
        let world = &self.world;
        self.inventory(actor)?;
        let company = enemy.is_some()
            && frame.mode.team_play()
            && frame.players.iter().any(|p| {
                actor.allied(p)
                    && p.id != actor.id
                    && p.alive()
                    && within(actor.pos, p.pos, CLOSE_QUARTERS * 2)
            });
        world.raw_set("tick", frame.tick)?;
        world.raw_set("enemy", enemy.map(|t| t.id))?;
        world.raw_set("guard", enemy.is_some_and(|t| t.guard))?;
        world.raw_set("distance", target.map_or(-1, |t| t.gap(actor)))?;
        world.raw_set("health", actor.hp)?;
        world.raw_set("holding", actor.weapon as u8)?;
        world.raw_set("armed", tactics::gun(actor))?;
        world.raw_set("squad", company)?;
        world.raw_set(
            "blocked",
            target.is_some_and(|t| {
                shooting::ally_at_risk(frame, actor, t.pos + EYES, Weapon::Pistol)
            }),
        )?;
        world.raw_set("stage", frame.objectives.zone.stage)?;
        world.raw_set("urgent", urgent)?;
        world.raw_set("advancing", advancing)?;
        world.raw_set("report", request)?;
        world.raw_set("flagApproach", utility::flag_screen(frame, actor).is_some())?;
        world.raw_set(
            "mineTarget",
            target.is_some_and(|t| !t.subject.guard && utility::mine_target(frame, actor, t)),
        )?;
        world.raw_set("lastSeen", last_seen)?;
        world.raw_set("alert", alert)?;
        world.raw_set("airborne", actor.motion.airborne())?;
        world.raw_set("height", target.map_or(0, |t| actor.pos.z - t.pos.z))?;
        world.raw_set("enemyAirborne", target.is_some_and(|t| t.airborne))?;
        world.raw_set(
            "duty",
            match self.style.duty {
                tactics::Duty::Anchor => "anchor",
                tactics::Duty::Scout => "scout",
                tactics::Duty::Support => "support",
            },
        )?;
        world.raw_set("roll", self.style.roll(frame.tick / (HZ * 2), 100))?;
        self.policy.budget.set(4_000);
        let (gun, action, left): (Option<u8>, mlua::LuaString, Option<bool>) =
            self.policy
                .decide
                .call((&self.profile, world, &self.memory))?;
        let action = match action.to_str()?.as_ref() {
            "advance" => Action::Advance,
            "hold" => Action::Hold,
            "cover" => Action::Cover,
            "strafe" => Action::Strafe,
            "flank" => Action::Flank,
            "assist" => Action::Assist,
            "watch" => Action::Watch,
            "peek" => Action::Peek,
            "trap" => Action::Trap,
            "screen" => Action::Screen,
            _ => return Err(Error::runtime("invalid bot maneuver")),
        };
        let weapon = weapon(gun)?;
        if weapon.is_some_and(|w| actor.ammo[w as usize] == 0) {
            return Err(Error::runtime("bot selected an empty weapon"));
        }
        self.seen = enemy;
        self.health = actor.hp;
        self.urgent = urgent;
        self.advancing = advancing;
        self.request = request;
        self.duty = self.style.duty;
        self.airborne = actor.motion.airborne();
        self.order = Order {
            weapon,
            action,
            left: left.unwrap_or_default(),
        };
        Ok(self.order)
    }
}

#[cfg(test)]
mod tests;
