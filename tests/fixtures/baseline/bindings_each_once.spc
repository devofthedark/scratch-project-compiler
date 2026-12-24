// Every [stdcall] binding from the README, called once.
fn move_steps(num steps) [stdcall] {
    __scratch_stdcall_hook_void("motion_movesteps", "STEPS", steps);
}
fn turn_right_by(num angle) [stdcall] {
    __scratch_stdcall_hook_void("motion_turnright", "DEGREES", angle);
}
fn turn_left_by(num angle) [stdcall] {
    __scratch_stdcall_hook_void("motion_turnleft", "DEGREES", angle);
}
fn move_to(str loc) [stdcall] {
    __scratch_stdcall_hook_void("motion_goto", "FIELD_BEGIN", "_random_", "_mouse_", "FIELD_END", "inputs", "motion_goto_menu", "TO", loc);
}
fn move_to(num x, num y) [stdcall] {
    __scratch_stdcall_hook_void("motion_gotoxy", "X", x, "Y", y);
}
fn glide_to(str loc, num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glideto", "FIELD_BEGIN", "_random_", "_mouse_", "FIELD_END", "inputs", "motion_glideto_menu", "TO", loc, "SECS", time);
}
fn glide_to(num x, num y, num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glidesecstoxy", "X", x, "Y", y, "SECS", time);
}
fn set_direction(num angle) [stdcall] {
    __scratch_stdcall_hook_void("motion_pointindirection", "DIRECTION", angle);
}
fn change_x_by(num dx) [stdcall] {
    __scratch_stdcall_hook_void("motion_changexby", "DX", dx);
}
fn change_y_by(num dy) [stdcall] {
    __scratch_stdcall_hook_void("motion_changeyby", "DY", dy);
}
fn set_xpos(num x) [stdcall] {
    __scratch_stdcall_hook_void("motion_setx", "X", x);
}
fn set_ypos(num y) [stdcall] {
    __scratch_stdcall_hook_void("motion_sety", "Y", y);
}
fn if_on_edge_bounce() [stdcall] {
    __scratch_stdcall_hook_void("motion_ifonedgebounce");
}
fn set_rotation_style(str style) [stdcall] {
    __scratch_stdcall_hook_void("motion_setrotationstyle", "FIELD_BEGIN", "left-right", "don't rotate", "all around", "FIELD_END", "fields", "STYLE", style);
}
fn xpos() -> num [stdcall] {
    return __scratch_stdcall_hook_return("motion_xposition");
}
fn ypos() -> num [stdcall] {
    return __scratch_stdcall_hook_return("motion_yposition");
}
fn direction() -> num [stdcall] {
    return __scratch_stdcall_hook_return("motion_direction");
}
fn switch_to_next_costume() [stdcall] {
    __scratch_stdcall_hook_void("looks_nextcostume");
}
fn switch_to_next_backdrop() [stdcall] {
    __scratch_stdcall_hook_void("looks_nextbackdrop");
}
fn change_size_by(num dsize) [stdcall] {
    __scratch_stdcall_hook_void("looks_changesizeby", "CHANGE", dsize);
}
fn set_size(num new_size) [stdcall] {
    __scratch_stdcall_hook_void("looks_setsizeto", "SIZE", new_size);
}
fn change_visual_effect_by(str effect, num delta) [stdcall] {
    __scratch_stdcall_hook_void("looks_changeeffectby", "FIELD_BEGIN", "COLOR", "FISHEYE", "WHIRL", "PIXELATE", "MOSAIC", "BRIGHTNESS", "GHOST", "FIELD_END", "fields", "EFFECT", effect, "CHANGE", delta);
}
fn set_visual_effect_to(str effect, num strength) [stdcall] {
    __scratch_stdcall_hook_void("looks_seteffectto", "FIELD_BEGIN", "COLOR", "FISHEYE", "WHIRL", "PIXELATE", "MOSAIC", "BRIGHTNESS", "GHOST", "FIELD_END", "fields", "EFFECT", effect, "VALUE", strength);
}
fn show_sprite() [stdcall] {
    __scratch_stdcall_hook_void("looks_show");
}
fn hide_sprite() [stdcall] {
    __scratch_stdcall_hook_void("looks_hide");
}
fn size() -> num [stdcall] {
    return __scratch_stdcall_hook_return("looks_size");
}
fn stop_all_sounds() [stdcall] {
    __scratch_stdcall_hook_void("sound_stopallsounds");
}
fn change_sound_effect_by(str effect, num delta) [stdcall] {
    __scratch_stdcall_hook_void("sound_changeeffectby", "FIELD_BEGIN", "PITCH", "PAN", "FIELD_END", "fields", "EFFECT", effect, "VALUE", delta);
}
fn set_sound_effect_to(str effect, num value) [stdcall] {
    __scratch_stdcall_hook_void("sound_seteffectto", "FIELD_BEGIN", "PITCH", "PAN", "FIELD_END", "fields", "EFFECT", effect, "VALUE", value);
}
fn clear_sound_effects() [stdcall] {
    __scratch_stdcall_hook_void("sound_cleareffects");
}
fn change_volume_by(num volume) [stdcall] {
    __scratch_stdcall_hook_void("sound_changevolumeby", "VOLUME", volume);
}
fn set_volume(num volume) [stdcall] {
    __scratch_stdcall_hook_void("sound_setvolumeto", "VOLUME", volume);
}
fn volume() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sound_volume");
}
fn sleep(num secs) [stdcall] {
    __scratch_stdcall_hook_void("control_wait", "DURATION", secs);
}
fn ask_wait(num question) [stdcall] {
    __scratch_stdcall_hook_void("sensing_askandwait", "QUESTION", question);
}
fn set_drag_mode(str mode) [stdcall] {
    __scratch_stdcall_hook_void("sensing_setdragmode", "FIELD_BEGIN", "draggable", "not draggable", "FIELD_END", "fields", "DRAG_MODE", mode);
}
fn mouse_x() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_mousex");
}
fn mouse_y() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_mousey");
}
fn loudness() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_loudness");
}
fn timer_time() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_timer");
}
fn reset_timer() [stdcall] {
    __scratch_stdcall_hook_void("sensing_resettimer");
}
fn get_time_property(str property) -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_current", "FIELD_BEGIN", "YEAR", "MONTH", "DATE", "DAYOFWEEK", "HOUR", "MINUTE", "SECOND", "FIELD_END", "fields", "CURRENTMENU", property);
}
fn time() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_dayssince2000");
}
fn get_username() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_username");
}
fn random(num a, num b) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_random", "FROM", a, "TO", b);
}
fn round(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_round", "NUM", n);
}
fn apply_mathop(str operator, num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "abs", "floor", "ceiling", "sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "e ^", "10 ^", "FIELD_END", "fields", "OPERATOR", operator, "NUM", n);
}
on started {
    move_steps(2);
    turn_right_by(3);
    turn_left_by(4);
    move_to("_random_");
    move_to(6, 7);
    glide_to("_random_", 8);
    glide_to(8, 9, 10);
    set_direction(9);
    change_x_by(10);
    change_y_by(11);
    set_xpos(12);
    set_ypos(13);
    if_on_edge_bounce();
    set_rotation_style("left-right");
    num r14 = xpos();
    num r15 = ypos();
    num r16 = direction();
    switch_to_next_costume();
    switch_to_next_backdrop();
    change_size_by(21);
    set_size(22);
    change_visual_effect_by("COLOR", 24);
    set_visual_effect_to("COLOR", 25);
    show_sprite();
    hide_sprite();
    num r25 = size();
    stop_all_sounds();
    change_sound_effect_by("PITCH", 30);
    set_sound_effect_to("PITCH", 31);
    clear_sound_effects();
    change_volume_by(32);
    set_volume(33);
    num r32 = volume();
    sleep(35);
    ask_wait(36);
    set_drag_mode("draggable");
    num r36 = mouse_x();
    num r37 = mouse_y();
    num r38 = loudness();
    num r39 = timer_time();
    reset_timer();
    num r41 = get_time_property("YEAR");
    num r42 = time();
    num r43 = get_username();
    num r44 = random(46, 47);
    num r45 = round(r44);
    num r46 = apply_mathop("abs", r45);
}
