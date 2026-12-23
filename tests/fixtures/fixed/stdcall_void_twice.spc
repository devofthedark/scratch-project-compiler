fn mv(num s) [stdcall] { __scratch_stdcall_hook_void("motion_movesteps", "STEPS", s); }
on started {
    mv(1);
    mv(2);
}
