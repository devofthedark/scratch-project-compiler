// Where the result of a call can be read directly, and where it has to be copied. Functions that
// only return something would not be calls, so these do a little more.
fn next(num n) -> num { let more = n + 1; return more; }
fn same(num n) -> num { return next(n); }
fn sign(num n) -> num {
    if (n < 0) { let below = 0 - 1; return below; } else { return 1; }
}
fn nothing(bool early) { if (early) { return; } }
fn word() -> str { let text = "12"; return text; }
fn yes() -> bool { let result = true; return result; }
fn wait_for(bool ready) [stdcall] { __scratch_stdcall_hook_void("control_wait_until", "CONDITION", ready); }
on started {
    // Only the last call's result is still there when both are needed.
    let a = next(1) + next(2);
    a = next(next(3));
    a += next(4);
    say(next(5));
    say_for(next(6), 1);
    if (next(7) > 7) { a = 0; }
    // Read twice, but by the same block.
    let b = is_num(word());
    // The result decides whether the other call runs, and is needed again after it.
    b = yes() && yes();
    // Nothing reads this one.
    b = next(8) == "9";
    // These check again and again, and other scripts can run in between.
    while (next(a) < 9) { a++; }
    wait_for(yes());
    sleep(next(9));
    a = same(1) + sign(a);
    nothing(true);
}
