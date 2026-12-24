struct Point { num x; num y; }
struct Pet { str name; num age; Point at; Point home; }
Pet[] pets = [Pet("Bo", 3, Point(1, 2), Point(0, 0))];
on started {
    let p = Point(1, 2);
    // Scratch can look into a single list itself.
    if (contains(pets.age, p.x)) { say("a"); }
    say(index_of(pets.at.y, 2));
    // The names of the custom blocks say which field they are for.
    say(index_of(pets.at, p));
    if (contains(pets.home, p)) { say("b"); }
}
