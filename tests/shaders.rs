//! Parses and validates every shader without needing a GPU.
fn check(name: &str, src: &str) -> bool {
    match naga::front::wgsl::parse_str(src) {
        Err(e) => {
            eprintln!("--- {name}\n{}", e.emit_to_string(src));
            false
        }
        Ok(m) => match naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m) {
            Err(e) => {
                eprintln!("--- {name}\n{}", e.emit_to_string(src));
                false
            }
            Ok(_) => true,
        },
    }
}

#[test]
fn shaders_validate() {
    let common = include_str!("../src/shaders/common.wgsl");
    // Modules that draw the sky get sky.wgsl too, as in render.rs.
    let sky = include_str!("../src/shaders/sky.wgsl");
    // The constants render.rs injects before every module: the multisample
    // count (per-sample loops) and the cloud-shadow map side.
    // Mirrors render.rs's cfg: phones build at one sample and a 512-side
    // cloud-shadow map.
    let (samples, cs_res, det_n) = if cfg!(target_os = "android") { (1, 512, 512) } else { (4, 1024, 1024) };
    let ov = format!("const SAMPLES = {samples}u;\nconst CS_RES = {cs_res}.0;\n");
    let ov_det = format!("{ov}const N = {det_n};\n");
    let mut ok = check("noise3d", include_str!("../src/shaders/noise3d.wgsl"));
    // Mirrors render.rs's assembly exactly: every shading pass gets
    // {ov}{common}, and ONLY resolve (self-contained) goes without common —
    // 1.0.8 shipped dead because render.rs drifted from this mirror and
    // dropped common from composite/trees. Keep the two in step.
    ok &= check("resolve", &format!("{ov}{}", include_str!("../src/shaders/resolve.wgsl")));
    ok &= check("detail", &format!("{ov_det}{}", include_str!("../src/shaders/detail.wgsl")));
    ok &= check("ocean", include_str!("../src/shaders/ocean.wgsl"));
    ok &= check("shore", include_str!("../src/shaders/shore.wgsl"));
    for (name, src) in [
        ("lut", include_str!("../src/shaders/lut.wgsl")),
        ("terrain", include_str!("../src/shaders/terrain.wgsl")),
        ("photo", include_str!("../src/shaders/photo.wgsl")),
        ("post", include_str!("../src/shaders/post.wgsl")),
        ("particles_sim", include_str!("../src/shaders/particles_sim.wgsl")),
        ("particles_draw", include_str!("../src/shaders/particles_draw.wgsl")),
        ("roads", include_str!("../src/shaders/roads.wgsl")),
        ("trees", include_str!("../src/shaders/trees.wgsl")),
        ("vol", include_str!("../src/shaders/vol.wgsl")),
        ("ao", include_str!("../src/shaders/ao.wgsl")),
        ("taa", include_str!("../src/shaders/taa.wgsl")),
        ("airfield", include_str!("../src/shaders/airfield.wgsl")),
        ("lights", include_str!("../src/shaders/lights.wgsl")),
    ] {
        ok &= check(name, &format!("{ov}{common}\n{src}"));
    }
    // As in render.rs, buildings and instanced solids share the facade shading.
    let facade = include_str!("../src/shaders/facade.wgsl");
    for (name, src) in [("buildings", include_str!("../src/shaders/buildings.wgsl")), ("inst", include_str!("../src/shaders/inst.wgsl"))] {
        ok &= check(name, &format!("{ov}{common}\n{facade}\n{src}"));
    }
    for (name, src) in [("composite", include_str!("../src/shaders/composite.wgsl")), ("clouds", include_str!("../src/shaders/clouds.wgsl"))] {
        ok &= check(name, &format!("{ov}{common}\n{sky}\n{src}"));
    }
    // plane.wgsl takes the 747 deck's string table: checked in b747::deck's tests.
    assert!(ok, "shader errors above");
}

/// The reduced start-up profile (Mali) replaces turned-off effects with
/// the noop module. Every entry point name the renderer or the fluid
/// asks a noop pipeline for must exist in noop.wgsl: the full-screen
/// passes ask for "vs_full" even when off, and its absence made 9
/// pipelines invalid, failed every start-up attempt's validation scope,
/// and exited the app on a black screen (v1.0.15/v1.0.16 on the Lenovo
/// tablet). This test parses the noop module and checks the exact set
/// of names the off-profile paths request.
#[test]
fn noop_entry_points_cover_off_profile() {
    let src = include_str!("../src/shaders/noop.wgsl");
    assert!(check("noop", src), "noop.wgsl must validate");
    let module = naga::front::wgsl::parse_str(src).expect("noop.wgsl parses");
    let names: Vec<&str> = module.entry_points.iter().map(|e| e.name.as_str()).collect();
    for want in ["vs", "vs_full", "fs", "cs"] {
        assert!(names.contains(&want), "noop.wgsl is missing entry point {want} (has {names:?})");
    }
}
