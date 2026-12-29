//! Start-up regression locks from the v1.0.17 field log (Lenovo
//! TB336FU, Mali-G57 MC2): device lost creating the `obj` pipeline,
//! then a panic masking it. These read the source the way
//! tests/shaders.rs mirrors render.rs, because the failure needs a
//! real Mali driver to reproduce and CI has none.

const RENDER: &str = include_str!("../src/render.rs");
const FLUID: &str = include_str!("../src/fluid.rs");
const LIB: &str = include_str!("../src/lib.rs");

/// The two error-scope guards must never live in a tuple: a tuple drops
/// in declaration order (oom, then validation), wgpu requires reverse
/// push order, and the mismatch panicked while unwinding from the
/// device-lost bail — hiding the real error (v1.0.17).
#[test]
fn error_scopes_pop_in_reverse_order() {
    assert!(
        !RENDER.contains("(wgpu::ErrorScopeGuard, wgpu::ErrorScopeGuard)"),
        "error scope guards must not be held in a tuple (wrong drop order)"
    );
    let drop_impl = RENDER
        .split("impl Drop for ErrorScopes")
        .nth(1)
        .expect("ErrorScopes Drop exists");
    let val = drop_impl.find("self.val.take()").expect("val popped in Drop");
    let oom = drop_impl.find("self.oom.take()").expect("oom popped in Drop");
    assert!(val < oom, "validation scope must pop before the oom scope");
}

/// A pipeline the device died compiling is never logged "up", and
/// nothing more is created on a dead device.
#[test]
fn device_loss_stops_startup_before_up_log() {
    let pipe_up = RENDER.split("fn pipe_up").nth(1).expect("pipe_up exists");
    let lost_check = pipe_up.find("lost.load").expect("lost check in pipe_up");
    let up_log = pipe_up.find("pipeline {n} up").expect("up log in pipe_up");
    assert!(lost_check < up_log, "lost check must precede the up log");
    assert!(RENDER.contains("fn pipe_begin"), "fail-fast before creation");
}

/// Turned-off effects clone dummy pipelines instead of creating noop
/// pipelines in the start-up burst (19 in render.rs + 12 in fluid.rs
/// on the v1.0.17 Mali profile).
#[test]
fn off_effects_clone_dummies() {
    // 13 since v1.0.19: the four aircraft-variant dummy clones are
    // gone, those pipelines are lazy Option slots now, never dummies.
    assert!(RENDER.matches("dummy_render.clone()").count() >= 13);
    assert!(RENDER.matches("dummy_compute.clone()").count() >= 2);
    assert!(FLUID.contains("dummy_cp"), "fluid clones one dummy compute");
    assert!(FLUID.contains("dummy_rp"), "fluid clones one dummy render");
    // The settings can flip AO back on; the frame gates on availability.
    assert!(RENDER.contains("self.ao && self.ao_available"));
}

/// Each retry is a smaller tier, and an `obj` loss blacklists its
/// variants across attempts and runs.
#[test]
fn retry_ladder_shrinks_by_tier() {
    assert!(LIB.contains("p.tier = attempt - 1"));
    assert!(LIB.contains("\"obj variants\" => p.obj_variants = false"));
    assert!(RENDER.contains("effective profile tier"));
}

/// v1.0.18 field log: 24 pipelines up, then the process died in
/// silence compiling the one ~240 KB `obj` module at start-up. The
/// menu must show without compiling any aircraft pipeline: no `obj`
/// module assembled in Renderer::new, lazy per-kind creation in
/// render(), one pipeline per frame, marker written before compile.
#[test]
fn obj_compiles_lazily_after_the_menu() {
    assert!(!RENDER.contains("let m_obj ="), "start-up must not assemble the obj module");
    assert!(RENDER.contains("aircraft pipelines deferred"), "start-up logs the deferral");
    assert!(RENDER.contains("fn ensure_obj_pipeline"), "lazy creation exists");
    assert!(RENDER.contains("self.ensure_obj_pipeline(&f.objs)"), "render drives lazy creation");
    assert!(RENDER.contains("if objs.is_empty()"), "the menu (no objs) compiles nothing");
    assert!(RENDER.contains("mark_pending(&label)"), "marker written before compiling");
    assert!(RENDER.contains("obj_module_source(kind, slot.part())"), "pruned per-kind modules");
    assert!(LIB.contains("VERSION: &str = \"1.0.19\""), "version bumped");
}
