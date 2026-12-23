// stage
fn go() [stdcall] { __scratch_stdcall_hook_void("motion_movesteps", "STEPS", 1); }
on started {
    switch_backdrop("night");
    create_clone_of("cat");
}
