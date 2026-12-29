// Placeholder pipelines for effects the start-up profile turned off
// (StartupProfile, e.g. the reduced Mali profile): same layouts and
// formats as the real pipelines, so the frame's passes stay valid, but
// nothing is drawn or dispatched. Every entry point name the renderer
// asks a placeholder for must exist here — vs AND vs_full (the
// full-screen passes ask for vs_full even when their effect is off;
// missing it made 9 pipelines invalid on the Mali profile, every
// start-up attempt failed validation, and the app exited on a black
// screen: v1.0.15/v1.0.16 on the Lenovo tablet).
@vertex fn vs() -> @builtin(position) vec4f { return vec4f(0.0, 0.0, 0.0, 1.0); }
@vertex fn vs_full() -> @builtin(position) vec4f { return vec4f(0.0, 0.0, 0.0, 1.0); }
@fragment fn fs() {}
@compute @workgroup_size(4, 4, 1) fn cs() {}
