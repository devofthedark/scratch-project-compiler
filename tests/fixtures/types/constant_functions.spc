enum Mode { slow, fast }
const LEVELS = ["cave", "castle"];
const LAST = length(LEVELS) - 1;
const FIRST = to_uppercase(LEVELS[0]);
const HALF = floor(7 / 2);
const COLOR = rgb(255, 128, 0);
const WORDS = split("up,down", ",");
const FAST = Mode[length(Mode) - 1];

struct Pet { num hp = max(HALF, 5); num[] marks = slice([1, 2, 3], LAST); }

let total = sum([HALF, LAST]);
let words = WORDS;
Pet pet = Pet();

fn wait_for(num time = min(HALF, 10)) { sleep(time); }

on received(LEVELS[1]) {
    set_pen_color(COLOR);
    say(FIRST);
}
on started {
    const SIZE = length([1, 2, 3]) * 10;
    set_size(SIZE);
    wait_for();
    let other = Pet();
    if (FAST == Mode.fast) { say(join(words, " ")); }
}
