use {
    smash::{
        lua2cpp::L2CFighterCommon,
        phx::*,
        app::{sv_animcmd::*, lua_bind::*, *},
        lib::{lua_const::*, L2CValue, L2CAgent},
        app::lua_bind::StatusModule::status_kind,
        hash40
    },
    smash_script::*,
    smash::app::HitStatus,
    smashline::{*, Priority::*},
};


unsafe extern "C" fn effect_trailspecialairn1(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_fire"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_shot"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 1.0);
    if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_impact"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        }
    } else {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_impact"), Hash40::new("haver"), 0, 10, -1, -90, 180, 0, 1, true);
        }
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_fire_shot"), -1);
        // macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_sword_fire"), -1);
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_fire"), false, true);
    }
}

unsafe extern "C" fn effect_trailspecialairn12(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_fire"), true, true);
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_hold"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_fire_end"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_fire"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 29.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_shot"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, false);
    }
}

unsafe extern "C" fn effect_trailspecialairn1end(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_fire_hold"), true, true);
        // macros::EFFECT(agent, Hash40::new("trail_sword_fire_end"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        // macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_sword_fire"), -1);
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_fire"), false, true);
        macros::EFFECT(agent, Hash40::new("trail_fire_end"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_trailspecialairn1start(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_hold"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_fire"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
}

unsafe extern "C" fn effect_trailspecialairn2(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_ice"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_hold"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 24.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_shot"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 25.0);
    if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_impact"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        }
    } else {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_impact"), Hash40::new("haver"), 0, 10, -1, -90, 180, 0, 1, true);
        }
    }
    frame(agent.lua_state_agent, 40.0);
    if macros::is_excute(agent) {
        // macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_sword_ice"), -1);
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_ice"), false, true);
    }
}

unsafe extern "C" fn effect_trailspecialairn3(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_thunder_hold"), Hash40::new("haver"), 0, 12, 0, 0, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_thunder"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 26.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_thunder_shot"), Hash40::new("haver"), 0, 12, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 56.0);
    if macros::is_excute(agent) {
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_thunder"), false, true);
    }
}

unsafe extern "C" fn effect_trailspecialn1(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_fire"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -1.5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 1.0);
    if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_impact"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        }
    } else {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_impact"), Hash40::new("haver"), 0, 10, -1, -90, 180, 0, 1, true);
        }
    }
    frame(agent.lua_state_agent, 13.0);
    if macros::is_excute(agent) {
        macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_fire_shot"), -1);
        // macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_sword_fire"), -1);
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_fire"), false, true);
    }
}

unsafe extern "C" fn effect_trailspecialn12(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_fire"), true, true);
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_hold"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_fire_end"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_fire"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 29.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_shot"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, false);
    }
}

unsafe extern "C" fn effect_trailspecialn1end(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_fire_hold"), true, true);
        // macros::EFFECT(agent, Hash40::new("trail_sword_fire_end"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
        // macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_sword_fire"), -1);
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_fire"), false, true);
        macros::EFFECT(agent, Hash40::new("trail_fire_end"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn effect_trailspecialn1start(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_hold"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_fire"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW_NO_STOP(agent, Hash40::new("trail_fire_shot"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, false);
    }
}

unsafe extern "C" fn effect_trailspecialn2(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 0.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_hold"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_ice"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 23.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), -1.5, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 24.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_shot"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 25.0);
    if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_impact"), Hash40::new("haver"), 0, 10, -1, -90, 0, 0, 1, true);
        }
    } else {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("trail_ice_impact"), Hash40::new("haver"), 0, 10, -1, -90, 180, 0, 1, true);
        }
    }
    frame(agent.lua_state_agent, 40.0);
    if macros::is_excute(agent) {
        // macros::EFFECT_DETACH_KIND(agent, Hash40::new("trail_sword_ice"), -1);
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_ice"), false, true);
    }
}

unsafe extern "C" fn effect_trailspecialn3(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_thunder_hold"), Hash40::new("haver"), 0, 12, 0, 0, 0, 0, 1, true);
        // macros::EFFECT_FOLLOW(agent, Hash40::new("trail_sword_thunder"), Hash40::new("haver"), 0, 0, 0, -90, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 25.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_v_smoke_a"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 26.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("trail_thunder_shot"), Hash40::new("haver"), 0, 12, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 56.0);
    if macros::is_excute(agent) {
        // macros::EFFECT_OFF_KIND(agent, Hash40::new("trail_sword_thunder"), false, true);
    }
}

pub fn install() {
    Agent::new("kirby")
        .effect_acmd("effect_trailspecialairn1", effect_trailspecialairn1, Default)
        .effect_acmd("effect_trailspecialairn12", effect_trailspecialairn12, Default)
        .effect_acmd("effect_trailspecialairn1end", effect_trailspecialairn1end, Default)
        .effect_acmd("effect_trailspecialairn1start", effect_trailspecialairn1start, Default)
        .effect_acmd("effect_trailspecialairn2", effect_trailspecialairn2, Default)
        .effect_acmd("effect_trailspecialairn3", effect_trailspecialairn3, Default)
        .effect_acmd("effect_trailspecialn1", effect_trailspecialn1, Default)
        .effect_acmd("effect_trailspecialn12", effect_trailspecialn12, Default)
        .effect_acmd("effect_trailspecialn1end", effect_trailspecialn1end, Default)
        .effect_acmd("effect_trailspecialn1start", effect_trailspecialn1start, Default)
        .effect_acmd("effect_trailspecialn2", effect_trailspecialn2, Default)
        .effect_acmd("effect_trailspecialn3", effect_trailspecialn3, Default)
        .install();
}
