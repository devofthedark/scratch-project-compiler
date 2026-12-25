// Events of extensions, with menus that are blocks of their own. Functions that wait get a copy for each event.
let n = 0;
fn blink(num times) { for (let i = 0; i < times; i++) { sleep(0.5); } }
on makey_key_pressed("left arrow") { blink(1); }
on makey_key_pressed("w") { blink(2); }
on makey_code_pressed("up up a") { n += 1; }
on video_motion_above(20) { blink(3); }
on __scratch_hat_hook("microbit_whenButtonPressed", "FIELD_BEGIN", "A", "B", "FIELD_END", "inputs", "microbit_menu_buttons", "BTN", "B") { n += 2; }
