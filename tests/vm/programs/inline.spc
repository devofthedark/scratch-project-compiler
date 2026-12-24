// Functions that only return a small calculation become part of the statement, and give the same results as a call.
// expect: a = 25, zeros = 50, order = 3, later = 10, picked = 8, joined = Hi true!, loops = 4, sum = 60, both = true, neither = false, x = 81, texts = 5|six, exact = false, went_on = false
let speed = 2;
let a = 0;
let zeros = 0;
let order = 0;
let later = 0;
let picked = 0;
let joined = "";
let loops = 0;
let sum = 0;
let both = false;
let neither = true;
let x = 3;
let exact = true;
let went_on = false;
let ready = false;
let numbers = [7, 8, 9];
let texts = ["1", "2"];
fn square(num n) -> num { return n * n; }
fn minus(num n) -> num { return n - n; }
fn faster() -> num { return speed + 1; }
fn bump() -> num { speed = 10; return 0; }
fn number(num index) -> num { return numbers[index]; }
fn greet(bool loud) -> str { return "Hi " + str(loud) + "!"; }
fn is_big(num n) -> bool { return n > 9; }
fn pick(bool first, bool second) -> bool { return first && !second; }
fn is_same(str one, str other) -> bool { return one == other; }
fn is_ready() -> bool { return ready; }
fn first(num one, num other) -> num { return one; }
fn wait_for(bool done) [stdcall] { __scratch_stdcall_hook_void("control_wait_until", "CONDITION", done); }
fn recurse(num n) -> num { if (n < 1) { return 0; } return square(n) + recurse(n - 1); }
on started {
    a = square(square(2) + 1);
    for (let i = 0; i < 50; i++) { if (minus(random(1, 1000000)) == 0) { zeros++; } }
    // `faster` reads `speed` before `bump` changes it.
    order = faster() + bump();
    later = first(speed, bump());
    picked = number(square(1));
    joined = greet(is_big(10));
    while (square(loops) < 10) { loops++; }
    sum = recurse(4) + square(5) + first(5, 6);
    both = pick(is_big(square(4)), is_big(3)) && is_big(faster());
    neither = is_big(1) || pick(true, is_big(10));
    x = square(x);
    x = square(x);
    texts[minus(3)] = str(first(5, 1));
    texts[number(1) - number(0)] = "six";
    exact = is_same("07", "7");
}
// Calls run once, so this waits forever, although `ready` changes.
on started { wait_for(is_ready()); went_on = true; }
on started { sleep(0.05); ready = true; sleep(0.05); stop_all(); }
