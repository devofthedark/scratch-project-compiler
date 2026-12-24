// The pen blocks. `pen_setPenHueToNumber` is a hidden one from Scratch 2.
fn set_hue(num hue) [stdcall] { __scratch_stdcall_hook_void("pen_setPenHueToNumber", "HUE", hue); }
fn line(num size) { set_pen_size(size); pen_down(); move_steps(10); pen_up(); }
on started {
    erase_all();
    set_pen_color("#ff8000");
    set_pen_color(answer());
    set_pen_effect_to("transparency", 50);
    set_pen_effect_to(answer(), 50);
    change_pen_effect_by("color", 10);
    change_pen_size_by(2);
    set_hue(100);
    line(5);
    stamp();
}
// None of these blocks wait, so both scripts can use the same `line`.
on clicked { line(1); }
