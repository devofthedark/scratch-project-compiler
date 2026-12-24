// Nothing else runs in the middle of a `[no_refresh]` function, or of the functions it calls, unless it waits for a sound.
// sounds: a.wav
// expect: partly_at_once = false, partly_inside = false, partly_normal = true, while_playing = true, sum = 5050, fib_10 = 55, played = a|/a
let at_once = 0;
let inside = 0;
let normal = 0;
let partly_at_once = false;
let partly_inside = false;
let partly_normal = false;
let is_playing = false;
let while_playing = false;
let sum = 0;
let fib_10 = 0;
let done = false;

fn count_at_once() [no_refresh] { for (let i = 0; i < 100; i++) { at_once++; } }
fn count_inside() { for (let i = 0; i < 100; i++) { inside++; } }
fn call_inside() [no_refresh] { count_inside(); }
fn count_normal() { for (let i = 0; i < 100; i++) { normal++; } }
fn add_up(num last) -> num [no_refresh] {
    let total = 0;
    for (let i = 1; i <= last; i++) { total += i; }
    return total;
}
fn fib(num n) -> num [no_refresh] { if (n < 2) { return n; } let below = fib(n - 1); return below + fib(n - 2); }
fn play() [no_refresh] { is_playing = true; play_sound_and_wait("a"); is_playing = false; }

on started {
    count_at_once();
    call_inside();
    count_normal();
    sum = add_up(100);
    fib_10 = fib(10);
    play();
    done = true;
}
on started {
    while (!done) {
        if (at_once > 0 && at_once < 100) { partly_at_once = true; }
        if (inside > 0 && inside < 100) { partly_inside = true; }
        if (normal > 0 && normal < 100) { partly_normal = true; }
        if (is_playing) { while_playing = true; }
    }
}
