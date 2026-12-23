// A call on the right of && and || only runs if the left side does not decide the result.
// expect: a = true, b = false, c = true, d = false, calls = 2, i = 3, checks = 3, e = true, f = 0, g = true, h = 0, j = true, k = 0, l = true, m = 6
num calls = 0;
fn yes() -> bool { calls = calls + 1; return true; }

num checks = 0;
fn check(num n) -> bool { checks = checks + 1; return true; }

fn down(num n) -> bool { return n <= 0 || down(n - 1); }

// The left side is read before the call.
num x = 1;
fn change() -> bool { x = 2; return true; }

// A parameter that is used inside and after the skipped part still gets its value.
num seen = 0;
fn see(num n) -> bool { seen = seen + n; return true; }
fn same(num n) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", n, "NUM2", 0); }
fn either(num n) -> bool [stdcall] {
    return __scratch_stdcall_hook_return("operator_or", "OPERAND1", n > 5 && see(n), "OPERAND2", n == 3);
}
on started {
    let a = 1 == 1 || yes();
    let b = 1 == 2 && yes();
    let c = 1 == 2 || yes();
    let d = 1 == 1 && !yes();
    num i = 0;
    while (i < 3 && check(i)) { i = i + 1; }
    let e = down(5);
    num f = 0;
    if (x == 2 && change()) { f = 1; }
    let g = x == 1 && change();
    num three = 3;
    let j = either(same(three));
    num h = seen;
    num k = 0;
    if (is_num(same(three)) == (three > 5 && see(1))) { k = 1; }
    let l = either(same(three + 3));
    num m = seen;
}
