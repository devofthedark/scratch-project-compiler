struct Point { num x; num y; }
struct Pet { str name; Point at; }
Pet[] pets = [];
fn same(Pet a, Pet b) -> bool { return a == b; }
fn made(num x) -> Point { let y = x; return Point(x, y); }
on started {
    let p = Point(1, 2);
    if (p == Point(1, 3)) { say("a"); }
    if (p != made(2)) { say("b"); }
    // Text without a digit cannot be mistaken for a number.
    if (pets[0] == Pet("Bo", p)) { say("c"); }
    if (same(pets[0], pets[random(1, 2)])) { say("d"); }
}
