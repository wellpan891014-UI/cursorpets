use cat_core::{CatAction, CatWorld, PhysicsParams, RenderState};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};
use std::f32::consts::{PI, TAU};
use std::io::Write;

#[test]
#[ignore = "explicit frame export; set CURSORPETS_PREVIEW_DIR to an output directory"]
fn dump_preview_frames() {
    let dir = std::env::var("CURSORPETS_PREVIEW_DIR").expect("set an explicit output directory");
    std::fs::create_dir_all(&dir).unwrap();
    let mut rig = ProceduralCatRig::new();
    let actions = [
        ("idle", CatAction::Idle), ("walk", CatAction::Walk), ("run", CatAction::Run),
        ("paw_left", CatAction::PawLeft), ("paw_both", CatAction::PawBoth),
        ("sleep", CatAction::Sleep), ("roll", CatAction::Roll), ("stretch", CatAction::Stretch),
        ("feed", CatAction::Feed),
    ];
    for (name, action) in actions {
        for i in 0..16 {
            let phase = i as f32 / 16.0;
            let yaw = if name == "feed" { phase * TAU } else { 0.35 * PI };
            let s = RenderState {
                action, yaw,
                action_progress: phase,
                anim_time: phase * action.duration(),
                total_time: phase * 2.0,
                roll_angle: TAU * phase,
                gait_phase: TAU * phase * 2.0,
                ..CatWorld::new(PhysicsParams::default()).snapshot()
            };
            let px = rig.render_frame(&s).to_vec();
            let mut f = std::fs::File::create(format!("{dir}/{name}_{i:02}.raw")).unwrap();
            f.write_all(&px).unwrap();
        }
    }
    std::fs::write(format!("{dir}/size.txt"), RIG_TEX_SIZE.to_string()).unwrap();
}
