struct Point { num x; num y; }
struct Pet { str name; Point at; }
struct One { num value; }
Point[] path = [Point(1, 2)];
Pet[] pets = [];
One[] ones = [One(1)];
on started {
    let p = Point(3, 4);
    if (contains(path, p)) { say("a"); }
    say(index_of(path, Point(p.y, p.x)));
    if (!contains(pets, Pet("Bo", p))) { say("b"); }
    // Scratch can look into a single list itself.
    if (contains(ones, One(p.x))) { say("c"); }
}
