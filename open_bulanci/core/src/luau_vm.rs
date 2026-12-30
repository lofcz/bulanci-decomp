use crate::engine::EngineSimulation;
pub use crate::levels::GlobalVarValue;
use crate::levels::{Host, HostNotification, LevelState};
use mlua::{Error, Function, Lua, MultiValue, Result, Table, Value, VmState};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

const ENGINE_CALLS: &str = "
    get_global set_global rand create_anim create_image create_obstacle set_obstacle_bounds
    set_order_axis insert_bulanci insert_view set_insert_mode load_preface set_music set_active
    bind_to_slot resort_depth set_position show_view hide_view evaluate_and_return_first get_slot
    set_anim pause_anim play_slot_sound set_anim_stop_frame fire_shot register_timer resume_timer
    suspend_timer release_timer set_timer_delay define_simple_trace_area is_server strm_send
    set_comm_strm is_net set_opacity set_image_mask play_anim set_timer_data get_timer_data
    define_trace_area teleport_player teleport_player_to remove_view is_animation_playing seek_anim
    new_collection collection_count collection_resize collection_get collection_set collection_remove
    collection_insert free_object get_resource fire_shot_ex enable_fire_through insert_vampires
    insert_opponent create_mine strm_create_mem strm_destroy strm_read strm_write strm_seek
    strm_set_size strm_get_pos strm_get_size get_tunable set_tunable
";

pub(crate) struct Program {
    lua: Lua,
    engine: Table,
    budget: Rc<Cell<usize>>,
}

impl Program {
    pub fn new() -> Result<Self> {
        let lua = Lua::new();
        lua.set_memory_limit(32 * 1024 * 1024)?;
        let budget = Rc::new(Cell::new(0usize));
        let remaining = budget.clone();
        lua.set_interrupt(move |_| {
            let count = remaining.get();
            if count == 0 {
                return Err(Error::runtime("level script exceeded instruction limit"));
            }
            remaining.set(count - 1);
            Ok(VmState::Continue)
        });
        budget.set(100_000);
        lua.sandbox(true)?;
        let engine = lua.create_table()?;
        let bind: Function = lua.load(
            "return function(e, name) e[name] = function(...) return e.dispatch(name, ...) end end"
        ).eval()?;
        for name in ENGINE_CALLS.split_ascii_whitespace() {
            bind.call::<()>((&engine, name))?;
        }
        lua.register_module("@engine", engine.clone())?;
        lua.globals().set("engine", engine.clone())?;
        Ok(Self {
            lua,
            engine,
            budget,
        })
    }

    fn with_host<T>(&self, host: &mut Host<'_>, f: impl FnOnce(&Lua) -> Result<T>) -> Result<T> {
        self.budget.set(250_000);
        let host = RefCell::new(host);
        self.lua.scope(|scope| {
            let dispatch =
                scope.create_function(|lua, (name, args): (mlua::LuaString, MultiValue)| {
                    let name = name.to_str()?;
                    let perform = |op: &str| -> Result<Value> {
                        let (result, notifications) = {
                            let mut host = host.borrow_mut();
                            let result = host.dispatch(lua, op, &args)?;
                            (result, std::mem::take(&mut host.notifications))
                        };
                        let mut pending = VecDeque::from(notifications);
                        while let Some(event) = pending.pop_front() {
                            let (name, args) = match event {
                                HostNotification::Image(id, marker) => {
                                    let Some(slot) = host.borrow().image_slot(id) else {
                                        continue;
                                    };
                                    ("ImageNotify", (i32::from(slot), i32::from(marker)))
                                }
                                HostNotification::ResumeAnimation { id, repeat } => {
                                    host.borrow_mut().resume_animation(id, repeat);
                                    continue;
                                }
                                HostNotification::EnterZone(id, slot) => {
                                    ("EnterZone", (id, i32::from(slot)))
                                }
                                HostNotification::LeaveZone(id, slot) => {
                                    ("LeaveZone", (id, i32::from(slot)))
                                }
                                HostNotification::Hit {
                                    victim,
                                    attacker,
                                    flags,
                                } => {
                                    let hit: Function = lua.globals().get("Hit")?;
                                    let credit =
                                        hit.call::<Option<i32>>((victim, attacker, flags & 3))?;
                                    if credit.unwrap_or(0) != 0 {
                                        pending.push_front(HostNotification::HitSuccess {
                                            attacker,
                                            victim,
                                        });
                                    }
                                    continue;
                                }
                                HostNotification::HitSuccess { attacker, victim } => {
                                    if !host.borrow().script_target(attacker) {
                                        continue;
                                    }
                                    ("HitSuccess", (i32::from(attacker), i32::from(victim)))
                                }
                                HostNotification::FinishShot(effect) => {
                                    host.borrow_mut().finish_shot(effect);
                                    continue;
                                }
                                HostNotification::ContinueSeek {
                                    id,
                                    target,
                                    remaining,
                                } => {
                                    let mut host = host.borrow_mut();
                                    host.seek_frames(id, target, remaining)?;
                                    pending.extend(host.notifications.drain(..));
                                    continue;
                                }
                            };
                            let notify: Function = lua.globals().get(name)?;
                            notify.call::<()>(args)?;
                        }
                        Ok(result)
                    };
                    if matches!(&*name, "play_anim" | "set_anim") {
                        perform("pause_anim")?;
                    }
                    perform(&name)
                })?;
            self.engine.raw_set("dispatch", dispatch)?;
            let result = f(&self.lua);
            self.engine.raw_set("dispatch", Value::Nil)?;
            result
        })
    }

    pub fn load(&self, source: &str, name: &str) -> Result<()> {
        self.budget.set(250_000);
        self.lua.load(source).set_name(name).exec()
    }

    pub fn call(&self, host: &mut Host<'_>, name: &str, args: &[i32]) -> Result<i32> {
        self.with_host(host, |lua| {
            let function: Function = lua.globals().get(name)?;
            let args = MultiValue::from_iter(args.iter().map(|&v| Value::Integer(v.into())));
            Ok(function.call::<Option<i32>>(args)?.unwrap_or(0))
        })
    }
}

pub struct LuauScriptEngine {
    program: Program,
    simulation: Rc<RefCell<EngineSimulation>>,
    state: RefCell<LevelState>,
}

impl LuauScriptEngine {
    pub fn new(simulation: Rc<RefCell<EngineSimulation>>) -> Result<Self> {
        Ok(Self {
            program: Program::new()?,
            simulation,
            state: RefCell::new(LevelState::standalone()),
        })
    }

    pub fn load_level_script(&self, source: &str) -> Result<()> {
        let mut state = self.state.borrow_mut();
        let mut sim = self.simulation.borrow_mut();
        let mut host = Host::new(&mut state, &mut sim);
        self.program
            .with_host(&mut host, |lua| lua.load(source).exec())
    }

    fn call(&self, name: &str, args: &[i32]) -> Result<()> {
        let mut state = self.state.borrow_mut();
        let mut sim = self.simulation.borrow_mut();
        state.invoke(&self.program, &mut sim, name, args)?;
        Ok(())
    }

    pub fn call_on_init(&self) -> Result<()> {
        self.call("Initialize", &[])
    }
    pub fn call_on_game_start(&self) -> Result<()> {
        self.call("Start", &[])
    }
    pub fn call_on_timer(&self, id: i32) -> Result<()> {
        self.call("Timer", &[id])
    }
    pub fn call_on_enter(&self, zone: i32, slot: i32) -> Result<()> {
        self.call("EnterZone", &[zone, slot])
    }
    pub fn call_on_leave(&self, zone: i32, slot: i32) -> Result<()> {
        self.call("LeaveZone", &[zone, slot])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunables_can_be_changed_by_the_script() {
        let sim = Rc::new(RefCell::new(EngineSimulation::new()));
        let speed = sim.borrow().tunables.bullet_speed;
        let engine = LuauScriptEngine::new(sim.clone()).unwrap();
        engine
            .load_level_script(
                r#"
            local base = engine.get_tunable("bullet_speed")
            assert(engine.set_tunable("player_speed", base + 3))
            assert(not engine.set_tunable("missing", 1))
        "#,
            )
            .unwrap();
        assert_eq!(sim.borrow().tunables.player_speed, speed + 3);
    }
}
