# Scratch Project Compiler
A text-based programming language to help students transition from block-based programming to text-based in a familiar environment.

WARNING: This is very much a proof-of-concept, if you wish to use this, you are on your own.

Here's a code snippet to help you get started:

```
fn add(num a, num b) -> num {
    return a + b;
}
num c = add(100, add(10, 7));
```

## Building

You need [Rust](https://rustup.rs) 1.89 or newer. This puts the `spc` command on your path:

```
cargo install --path .
```

## Using it

```
spc new my-game          # create a project (in the current folder if you leave out the name)
cd my-game
spc sprite new cat       # add a sprite
spc                      # compile everything into project.sb3 (same as "spc build")
spc sprite delete cat    # delete a sprite and its folder
```

Open `project.sb3` in the [Scratch editor](https://scratch.mit.edu/projects/editor/) with File > Load from your
computer.

The project folder is the stage, and each sprite has a folder of its own. Every one of them holds:

- `script.spc`: the code, which runs when the green flag is clicked.
- `costumes/`: SVG pictures. `default_costume` in `config.json` names the one to start with, without `.svg`.
- `config.json`: settings such as the starting position, size and layer.

## The language

- `let x = 1;` creates a variable, and `x = 2;` changes it. A variable keeps the type of its first value: `num` for
  numbers, `str` for text such as `"hello"`, or `bool` for `true` and `false`. You can also write the type yourself, as
  in `num x = 1;`.
- Operators, from tightest to loosest: `!` and unary `-`, then `* / %`, `+ -`, `< > <= >=`, `== !=`, `&&`, `||`.
- Values of different types are never equal: `"4" == 4` is `false`, and `"4" != 4` is `true`. Convert one side first, as
  in `num("4") == 4`.
- Two texts are equal if they have the same characters, so `"07" == "7"` is `false`. Upper and lower case count as the
  same: `"A" == "a"` is `true`.
- `+` only adds numbers. `join("Score: ", score)` makes text out of two or more values.
- `num(...)` turns text into a number, but gives 0 if it is not one, so check it with `is_num(...)` first. `str(...)` turns
  a number into text.
- `if (...) { }` and `while (...) { }` need a `bool`, such as a comparison. After an `if` you can add
  `else if (...) { }` and `else { }`.
- `&&` and `||` stop early: in `a > 0 && check(a)`, `check` only runs if `a > 0`.
- `fn name(num a, str b) -> num { }` creates a function. Leave out `-> num` if it returns nothing. Functions have to
  come before the code that uses them, can call themselves, and can share a name if their parameter types differ.
- A variable only exists inside the `{ }` that creates it, so two loops can both have an `i`. To use a variable after an
  `if` or `while`, create it before. A name cannot be used again while its variable still exists, except that a function
  can have its own variable with the name of one outside it.
- Variables that the stage creates outside every `{ }` can be used by every sprite.
- `[stdcall]` functions stand for a single Scratch block, like the ones below.

Two things work differently from most languages, because of how Scratch runs projects:

- Function calls run before the rest of their statement, from left to right. In `a + next()`, `a` is read after `next`
  has run. Only `&&` and `||` finish their left side before a call on their right. `[stdcall]` functions are part of the
  statement itself, so they do not run early.
- Scratch starts the scripts of the sprites before the stage's, and variables keep their values from the last run. If a
  sprite needs a stage variable right away, end the stage's script with `num ready = 1;` and start the sprite's with
  `ready = 0; while (ready == 0) { }`. Without `ready = 0;`, the sprite only waits the first time the project runs.

A function that calls itself keeps its variables in a Scratch list, which holds 200,000 values. Going deeper than
that gives wrong results without an error.

## Scratch blocks

The following is a binding to the standard scratch blocks provided by default:

```
// Movement category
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

fn move_to_random() {
    move_to("_random_");
}

fn move_to_mouse() {
    move_to("_mouse_");
}

fn move_to(num x, num y) [stdcall] {
    __scratch_stdcall_hook_void("motion_gotoxy", "X", x, "Y", y);
}

fn glide_to(str loc, num time) [stdcall] {
    __scratch_stdcall_hook_void("motion_glideto", "FIELD_BEGIN", "_random_", "_mouse_", "FIELD_END", "inputs", "motion_glideto_menu", "TO", loc, "SECS", time);
}

fn glide_to_random(num time) {
    glide_to("_random_", time);
}

fn glide_to_mouse(num time) {
    glide_to("_mouse_", time);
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

// Looks category

fn say(str message) [stdcall] {
    __scratch_stdcall_hook_void("looks_say", "MESSAGE", message);
}

fn say(num message) [stdcall] {
    __scratch_stdcall_hook_void("looks_say", "MESSAGE", message);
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

// Sound Category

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

// Control Category

fn sleep(num secs) [stdcall] {
    __scratch_stdcall_hook_void("control_wait", "DURATION", secs);
}

// Sensing category

fn ask_wait(str question) [stdcall] {
    __scratch_stdcall_hook_void("sensing_askandwait", "QUESTION", question);
}

fn answer() -> str [stdcall] {
    return __scratch_stdcall_hook_return("sensing_answer");
}

// Asks again until the answer is a number.
fn ask_number(str question) -> num {
    ask_wait(question);
    while (!is_num(answer())) {
        ask_wait(question);
    }
    return num(answer());
}

fn set_drag_mode(str mode) [stdcall] {
    __scratch_stdcall_hook_void("sensing_setdragmode", "FIELD_BEGIN", "draggable", "not draggable", "FIELD_END", "fields", "DRAG_MODE", mode);
}

fn set_not_draggable() {
    set_drag_mode("not draggable");
}

fn set_draggable() {
    set_drag_mode("draggable");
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

fn get_year() -> num {
    return get_time_property("YEAR");
}

fn get_month() -> num {
    return get_time_property("MONTH");
}

fn get_day() -> num {
    return get_time_property("DATE");
}

fn get_dayofweek() -> num {
    return get_time_property("DAYOFWEEK");
}

fn get_hour() -> num {
    return get_time_property("HOUR");
}

fn get_minute() -> num {
    return get_time_property("MINUTE");
}

fn get_second() -> num {
    return get_time_property("SECOND");
}

fn time() -> num [stdcall] {
    return __scratch_stdcall_hook_return("sensing_dayssince2000");
}

fn get_username() -> str [stdcall] {
    return __scratch_stdcall_hook_return("sensing_username");
}

// Operators Category

fn random(num a, num b) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_random", "FROM", a, "TO", b);
}

fn round(num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_round", "NUM", n);
}

fn length(str text) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_length", "STRING", text);
}

fn letter_of(num position, str text) -> str [stdcall] {
    return __scratch_stdcall_hook_return("operator_letter_of", "LETTER", position, "STRING", text);
}

fn contains(str text, str part) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("operator_contains", "STRING1", text, "STRING2", part);
}

fn apply_mathop(str operator, num n) -> num [stdcall] {
    return __scratch_stdcall_hook_return("operator_mathop", "FIELD_BEGIN", "abs", "floor", "ceiling", "sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "e ^", "10 ^", "FIELD_END", "fields", "OPERATOR", operator, "NUM", n);
}

fn abs(num n) -> num {
    return apply_mathop("abs", n);
}

fn floor(num n) -> num {
    return apply_mathop("floor", n);
}

fn ceil(num n) -> num {
    return apply_mathop("ceiling", n);
}

fn sqrt(num n) -> num {
    return apply_mathop("sqrt", n);
}

fn sin(num n) -> num {
    return apply_mathop("sin", n);
}

fn cos(num n) -> num {
    return apply_mathop("cos", n);
}

fn tan(num n) -> num {
    return apply_mathop("tan", n);
}

fn asin(num n) -> num {
    return apply_mathop("asin", n);
}

fn acos(num n) -> num {
    return apply_mathop("acos", n);
}

fn atan(num n) -> num {
    return apply_mathop("atan", n);
}

fn ln(num n) -> num {
    return apply_mathop("ln", n);
}

fn log(num n) -> num {
    return apply_mathop("log", n);
}

fn epow(num n) -> num {
    return apply_mathop("e ^", n);
}

fn tenpow(num n) -> num {
    return apply_mathop("10 ^", n);
}

fn pow(num a, num b) -> num {
    return epow(b * ln(a));
}
```

## Development

```
cargo test                                            # everything except the next one
cd tests/vm && npm install --ignore-scripts && npm test    # run compiled projects in Scratch's own VM
```
