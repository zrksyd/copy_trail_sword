use skyline::{hooks::InlineCtx, patching::Patch};
use smash::lib::lua_const::*;
use smash::app::lua_bind::*;

static EXTRA_MODEL_NAME: &[u8] = b"copy_trail_sword\0";
const TRAIL_EXTRA_MODEL_OFFSET: usize = 0x50a0e60; // 13.0.4: 0x509fe60
const KIRBY_EXTRA_MODEL_RANGE_CHECK: usize = 0xba4a70;
const KIRBY_SIMPLE_UPDATE: usize = 0x341eba0;

#[skyline::hook(offset = KIRBY_EXTRA_MODEL_RANGE_CHECK, inline)]
unsafe fn trail_extra_model_spawn(ctx: &mut InlineCtx) {
    if ctx.registers[20].x() == *FIGHTER_KIND_TRAIL as u64 {
        ctx.registers[8].set_x((*FIGHTER_KIND_MARTH + 1) as u64);
    }
}


#[skyline::hook(offset = KIRBY_SIMPLE_UPDATE)]
unsafe fn simple_update(vtable: u64, weapon: *mut u64) {
    original!()(vtable, weapon);
    let simple_boma = *weapon.add(4);
    if WorkModule::get_int(simple_boma as *mut _, *WEAPON_KIRBY_HAT_INSTANCE_WORK_ID_INT_COPY_CHARA) == *FIGHTER_KIND_TRAIL {
        let kirby = WorkModule::get_int(simple_boma as *mut _, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
        let kirby_boma = smash::app::sv_battle_object::module_accessor(kirby);
        let status = StatusModule::status_kind(kirby_boma as *mut _);

        let statuses: &[i32] = &[
            *FIGHTER_KIRBY_STATUS_KIND_TRAIL_SPECIAL_N1_END,
            *FIGHTER_KIRBY_STATUS_KIND_TRAIL_SPECIAL_N1_SHOOT,
            *FIGHTER_KIRBY_STATUS_KIND_TRAIL_SPECIAL_N1,
            *FIGHTER_KIRBY_STATUS_KIND_TRAIL_SPECIAL_N2,
            *FIGHTER_KIRBY_STATUS_KIND_TRAIL_SPECIAL_N3,
        ];
        if statuses.contains(&status) {
            smash::app::lua_bind::VisibilityModule::set_whole(simple_boma as *mut _, true);
        }
    }
}

mod acmd;

#[skyline::main(name = "copy_trail_sword")]
pub fn main() {
    acmd::install();
    let _ = Patch::in_text(TRAIL_EXTRA_MODEL_OFFSET).data(EXTRA_MODEL_NAME.as_ptr() as u64);
    skyline::install_hook!(trail_extra_model_spawn);
    skyline::install_hook!(simple_update);
}
