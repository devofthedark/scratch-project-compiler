fn move_to(str loc) [stdcall] {
    __scratch_stdcall_hook_void("motion_goto", "FIELD_BEGIN", "_random_", "_mouse_", "FIELD_END", "inputs", "motion_goto_menu", "TO", loc);
}
fn move_to_random() { move_to("_random_"); }
fn move_to_mouse() { move_to("_mouse_"); }
on started {
    move_to_random();
    move_to_mouse();
}
