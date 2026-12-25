// Moving a slider changes the variable, also one that no script changes.
// actions: flag, steps 3, slide speed 7, slide kept 2.5, key a, wait, flag, steps 3, key b
// expect: before = 5, after = 7.5, again = 5, still = 2.5
let speed = 5;
keep let kept = 0;
keep let before = 0;
keep let after = 0;
let again = 0;
let still = 0;

on started {
    show(speed, min: 0, max: 10);
    show(kept, min: 0.0, max: 5);
}
on key_pressed("a") {
    before = 5;
    after = speed;
    repeat (2) { after += kept / 10; }
}
on key_pressed("b") {
    again = speed;
    still = kept;
}
