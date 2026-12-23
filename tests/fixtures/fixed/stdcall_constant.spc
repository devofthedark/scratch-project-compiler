fn f() [stdcall] { __scratch_stdcall_hook_void("motion_movesteps", "STEPS", 10); }
on started {
    f();
}
