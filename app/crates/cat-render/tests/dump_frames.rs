use cat_core::{CatAction, CatCoat, CatWorld, PhysicsParams, RenderState};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::io::Write;

#[test]
fn dump_preview_frames() {
    let dir = "/home/hatch/workspace/cursorpets/feed-preview";
    std::fs::create_dir_all(dir).unwrap();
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
            let yaw = 0.35 * PI;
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
    for (name, coat) in [("black",CatCoat::Black),("orange",CatCoat::Orange),("tuxedo",CatCoat::Tuxedo),("calico",CatCoat::Calico),("siamese",CatCoat::Siamese),("white",CatCoat::White),("mainecoon",CatCoat::MaineCoon)] {
        let s = RenderState { action: CatAction::Idle, yaw: 0.35*PI, action_progress: 0.5, anim_time: 1.0, total_time: 1.0, coat, ..CatWorld::new(PhysicsParams::default()).snapshot() };
        let px = rig.render_frame(&s).to_vec();
        std::fs::write(format!("{dir}/coat_{name}.raw"), &px).unwrap();
    }
    std::fs::write(format!("{dir}/size.txt"), RIG_TEX_SIZE.to_string()).unwrap();
}
