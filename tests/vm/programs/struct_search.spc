// `contains` and `index_of` find the same items as a loop with `==`.
// expect: numbers = 1 -1 -1 true false, first = 0, texts = 1 2 -1 -1, nested = 1 -1 true, single = 1 -1 0 -1, empty = -1 false -1 false, bools = 1 0 -1, calls = 2, before = 1, local = 1 0, recursive = 3, all = true, clicks = 2 -1, grown = 300, order = 0 0
// actions: flag, wait, click Stage
struct Point { num x; num y; }
struct Name { str text; num id; str other; }
struct Enemy { Name name; Point pos; }
struct Code { str code; }
struct One { num value; }
struct Flag { bool up; num id; }
Point[] points = [Point(1, 2), Point(2, 1), Point(2, 1)];
Name[] names = [Name("Bo", 1, "x"), Name("bo", 1, "x"), Name("bo", 1, "X")];
Enemy[] enemies = [Enemy(Name("a", 1, "7"), Point(1, 2)), Enemy(Name("a", 1, "07"), Point(1, 2))];
Code[] codes = [Code("07"), Code("7")];
One[] ones = [One(5)];
Flag[] flags = [Flag(true, 1), Flag(false, 1)];
Point[] nothing = [];
Name[] no_names = [];
Point[] many = [];
str numbers = ""; str texts = ""; str nested = ""; str single = ""; str empty = ""; str bools = ""; str local = "";
str clicks = ""; str order = "";
num first = 0; num calls = 0; num before = 0; num recursive = 0; num grown = 0;
bool all = false;

fn made(num x) -> Point { calls++; let p = Point(x, 1); return p; }
fn find(Name name) -> num { let at = index_of(names, name); return at; }
fn add_first(Point p) -> num { insert(points, 0, p); return 0; }
// Two functions have a list with the same name, one of them with another struct.
fn with_points() -> num { let list = [Point(0, 0), Point(3, 4)]; return index_of(list, Point(3, 4)); }
fn with_names() -> num { let list = [Name("a", 0, "b"), Name("a", 0, "c")]; return index_of(list, Name("a", 0, "b")); }
fn count(num n) -> num {
    if (n == 0) { return 0; }
    let mine = Point(2, n);
    let rest = count(n - 1);
    if (contains(points, Point(mine.x, 1))) { return rest + 1; }
    return rest;
}
on started {
    numbers = str(index_of(points, Point(2, 1))) + " " + str(index_of(points, Point(1, 1))) + " "
        + str(index_of(points, Point(3, 3))) + " " + str(contains(points, points[0])) + " " + str(contains(points, Point(2, 2)));
    first = index_of(points, Point(1, 2));
    texts = str(find(Name("bo", 1, "x"))) + " " + str(find(Name("bo", 1, "X"))) + " " + str(find(Name("BO", 1, "x"))) + " " + str(find(Name("bo", 2, "x")));
    let e = enemies[1];
    nested = str(index_of(enemies, e)) + " ";
    e.name.text = "A";
    nested += str(index_of(enemies, e)) + " " + str(contains(enemies, enemies[0]));
    single = str(index_of(codes, Code("7"))) + " " + str(index_of(codes, Code("007"))) + " " + str(index_of(ones, One(5))) + " " + str(index_of(ones, One(6)));
    // An item that does not exist is empty, and still not in the list.
    empty = str(index_of(nothing, nothing[0])) + " " + str(contains(nothing, Point(0, 0))) + " " + str(index_of(no_names, no_names[0])) + " " + str(contains(no_names, Name("", 0, "")));
    bools = str(index_of(flags, Flag(false, 1))) + " " + str(index_of(flags, Flag(1 == 1, 1))) + " " + str(index_of(flags, Flag(true, 2)));
    // Works out the struct once.
    if (contains(points, made(2)) && !contains(points, made(5))) { before = 1; }
    local = str(with_points()) + " " + str(with_names());
    recursive = count(3);
    all = contains(points, Point(1, 2)) && contains(names, names[2]) && index_of(points, Point(9, 9)) == -1;
    for (let i = 0; i < 300; i++) { add(many, Point(i, 300 - i)); }
    add(many, Point(0, 0));
    grown = index_of(many, Point(0, 0));
    // The search reads the list after the call that changes it.
    order = str(index_of(points, Point(2, 1))) + " " + str(add_first(Point(2, 1)));
}
// Another script gets a custom block of its own.
on clicked { clicks = str(find(Name("bo", 1, "X"))) + " " + str(index_of(names, Name("Bo", 2, "x"))); }
