fn style(str s) [stdcall] {
    __scratch_stdcall_hook_void("motion_setrotationstyle", "FIELD_BEGIN", "left-right", "all around", "FIELD_END", "fields", "STYLE", s);
}
on started {
    style("bogus");
}
