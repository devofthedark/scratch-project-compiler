// Each function needs a variable after calling itself, for a different reason.
fn id(num n) -> num { let same = n; return same; }
num seen = 0;
fn see(num n) { seen = seen + n; }
fn add(num a, num b) -> num [stdcall] { return __scratch_stdcall_hook_return("operator_add", "NUM1", a, "NUM2", b); }

fn needed_by_loop_body(num n) -> num {
    num t = n * 10;
    num s = 0;
    num i = 0;
    while (i < 2) {
        i = i + 1;
        s = s + t;
        if (n > 0) { needed_by_loop_body(n - 1); }
    }
    return s;
}
fn needed_after_if(num n) -> num {
    num t = n;
    if (n > 0) { needed_after_if(n - 1); }
    return t;
}
fn needed_in_if(num n) -> num {
    num t = n;
    if (n > 0) { needed_in_if(n - 1); }
    if (n > 1) { return t; }
    return 0;
}
fn overload(num n) -> num { return id(n) + id(n); }
fn overload(str s) -> num { return id(1) + overload(5); }
fn needed_in_argument(num n) -> num {
    if (n < 1) { return 0; }
    num t = n;
    num u = needed_in_argument(n - 1);
    return id(t) + u;
}
fn needed_in_next_round(num n) -> num {
    num total = 0;
    num i = 0;
    while (i < n) {
        total = total + 1;
        num below = needed_in_next_round(n - 1 - i);
        total = total + below;
        i = i + 1;
        if (i == n) { total = total + 1; }
    }
    return total;
}
fn needed_in_hook(num n) {
    if (n < 1) { return; }
    num t = n;
    needed_in_hook(n - 1);
    see(add(t, 0));
}
fn move(num steps) [stdcall] { __scratch_stdcall_hook_void("motion_movesteps", "STEPS", steps); }
fn needed_in_block(num n) {
    if (n < 1) { return; }
    num t = n;
    needed_in_block(n - 1);
    move(t);
}
on started {
    num a = needed_by_loop_body(2);
    num b = needed_after_if(3);
    num c = needed_in_if(3);
    num d = overload("x");
    num e = needed_in_argument(3);
    num f = needed_in_next_round(3);
    needed_in_hook(3);
    num g = seen;
    needed_in_block(3);
}
