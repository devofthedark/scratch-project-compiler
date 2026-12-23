fn style(str s) [stdcall] {
    __scratch_stdcall_hook_void("motion_setrotationstyle", "FIELD_BEGIN", "left-right", "FIELD_END", "fields", "STYLE", s);
}
fn g(str s) { style(s); }
