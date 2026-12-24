// The result of a call is read where the call left it if nothing can change it before, and copied if something can.
// expect: sum = 7, nested = 16, passed_on = 9, picked = 2, twice = true, both = true, ignored = 2, rounds = 3, items = 4|10, went_on = false
let sum = 0;
let nested = 0;
let passed_on = 0;
let picked = 0;
let twice = false;
let both = false;
let ignored = 0;
let rounds = 0;
let went_on = false;
let items = [0, 0];
fn next(num n) -> num { return n + 1; }
fn square(num n) -> num { return n * n; }
fn pass_on(num n) -> num { return square(n); }
fn pick(bool first) -> num { if (first) { let a = 1; return a; } else { let b = 2; return b; } }
fn word() -> str { return "12"; }
fn yes() -> bool { return true; }
fn no() -> bool { return false; }
fn count() -> num { ignored++; return ignored; }
fn wait_for(bool ready) [stdcall] { __scratch_stdcall_hook_void("control_wait_until", "CONDITION", ready); }
on started {
    sum = next(2) + square(2);
    nested = square(square(next(1)));
    passed_on = pass_on(3);
    picked = pick(false);
    twice = is_num(word());
    both = yes() && !no();
    count();
    if (count() == "2") { ignored = 100; }
    while (next(rounds) < 4) { rounds = next(rounds); }
    items[next(0)] = square(3) + 1;
    items[0] = square(2);
}
// `ready` has one value, so this waits forever, whatever the calls of the other script return in the meantime.
on started { wait_for(no()); went_on = true; }
on started {
    let is_on = false;
    for (let i = 0; i < 20; i++) { is_on = yes(); }
    stop_all();
}
