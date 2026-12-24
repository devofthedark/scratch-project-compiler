// Functions that only return a small calculation become part of the statement, unless that could change the result.
let speed = 2;
let items = [1, 2, 3];
fn half(num n) -> num { return n / 2; }
fn square(num n) -> num { return n * n; }
fn faster() -> num { return speed + 1; }
fn item(num index) -> num { return items[index]; }
fn is_big(num n) -> bool { return n > 9; }
fn pick(bool first, bool second) -> bool { return first && !second; }
fn key() -> str { return "space"; }
fn first(num a, num b) -> num { return a; }
fn bump() -> num { speed = 10; return 0; }
fn long(num n) -> num { return n + n + n + n + n + n + n + n + n + n + n + n; }
fn wait_for(bool ready) [stdcall] { __scratch_stdcall_hook_void("control_wait_until", "CONDITION", ready); }
on started {
    let a = half(3) + half(4);
    // An argument that is used twice is only worked out once.
    a = square(a);
    a = square(square(random(1, 6)));
    a = first(faster(), random(1, 6));
    a += item(half(4) - 1);
    items[half(2)] = item(0);
    let b = pick(is_big(a), a == 3);
    if (a > 0 && is_big(square(a))) { b = pick(b, true); }
    while (half(a) > 1) { a--; }
    while (square(a + 1) > 1) { a--; }
    wait_until(is_big(a) || key_pressed(key()));
    // `faster` has to read `speed` before `bump` changes it.
    a = faster() + bump();
    // This is too large to copy.
    a = long(1);
    // These work out their values again while they wait, but a call only runs once.
    wait_for(is_big(a));
    sleep(faster());
}
