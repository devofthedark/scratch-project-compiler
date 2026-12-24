// Sprites use the functions of the stage. They run as the sprite, but change the variables of the stage.
// expect: score = 111, log = |cat 3 4|dog 15, own = 20, cat.shown = 3 4, cat.sum = 55, cat.deep = 3 2 1 0, cat.hidden = own 2, cat.through = stage 2, cat.overload = text, cat.x = 7, dog.x = -7, dog.total_here = 15, cat.kept = 9
struct Point { num x; num y = 4; }
num score = 0;
str log = "";
num own = 0;
fn show(Point p) -> str { return str(p.x) + " " + str(p.y); }
fn award(num points) { score += points; }
fn note(str text) { log += "|" + text; }
fn sum(num n) -> num {
    let total = 0;
    for (let i = 1; i <= n; i++) { total += i; }
    return total;
}
fn deep(num n) -> str {
    if (n == 0) { return "0"; }
    let here = n;
    let rest = deep(n - 1);
    return str(here) + " " + rest;
}
fn name(num n) -> str { return "stage " + str(n); }
fn name_through(num n) -> str { return name(n); }
fn jump(num x) [stdcall] { __scratch_stdcall_hook_void("motion_setx", "X", x); }
// Declared below a function that has its own variable with this name.
num total = 100;
num n = 1;
on started { award(1); own = sum(4) * 2; }
//// sprite cat
str shown = ""; num sum = 0; str deep = ""; str hidden = ""; str through = ""; str overload = "";
num kept = 9;
fn name(num n) -> str { return "own " + str(n); }
fn name(str text) -> str { return "text"; }
on started {
    let p = Point(3);
    shown = show(p);
    award(10);
    sum = sum(10);
    deep = deep(3);
    hidden = name(2);
    through = name_through(2);
    overload = name("a");
    jump(7);
    note("cat " + show(p));
    send("next");
}
//// sprite dog
num total_here = 0;
on received("next") {
    award(100);
    let found = sum(5);
    total_here = found;
    jump(-7);
    note("dog " + str(found));
}
