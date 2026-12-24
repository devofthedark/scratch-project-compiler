// `contains` and `index_of` can look for one field of the items.
// expect: names = 1 2 -1 -1 true false, numbers = 2 -1 true, codes = 1 0, bools = 1, structs = 1 -1 0 true, deep = 2 0, changed = -1 0 2, function = 2 -1, recursive = 3, missing = -1 -1, same = 1 1, hidden = true false, clicks = 2 1
// actions: flag, wait, click Stage
struct Point { num x; num y; }
struct Tag { str text; num id; }
struct Enemy { str name; num hp; bool awake; Point pos; Point home; Tag tag; str code; }
struct Wrap { Point point; }
Enemy[] enemies = [
    Enemy("Al", 5, false, Point(1, 1), Point(7, 7), Tag("a", 1), "7"),
    Enemy("Bo", 6, true, Point(2, 1), Point(1, 1), Tag("A", 1), "07"),
    Enemy("bo", 9, true, Point(2, 1), Point(2, 1), Tag("b", 2), "007")
];
Wrap[] wraps = [Wrap(Point(1, 2)), Wrap(Point(3, 4))];
Enemy[] nobody = [];
str names = ""; str numbers = ""; str codes = ""; str structs = ""; str deep = ""; str changed = ""; str function = "";
str missing = ""; str same = ""; str hidden = ""; str clicks = "";
num bools = 0; num recursive = 0;

fn find(str name) -> num { let at = index_of(enemies.name, name); return at; }
// A struct with the name of the list hides it, so this is about the text.
fn has_letter(Enemy enemies, str letter) -> bool { return contains(enemies.name, letter); }
fn count(num n) -> num {
    if (n == 0) { return 0; }
    let mine = Point(2, n);
    let rest = count(n - 1);
    if (contains(enemies.pos, Point(mine.x, 1))) { return rest + 1; }
    return rest;
}
on started {
    names = str(index_of(enemies.name, "Bo")) + " " + str(index_of(enemies.name, "bo")) + " " + str(index_of(enemies.name, "BO"))
        + " " + str(index_of(enemies.name, "")) + " " + str(contains(enemies.name, "Al")) + " " + str(contains(enemies.name, "al"));
    numbers = str(index_of(enemies.hp, 9)) + " " + str(index_of(enemies.hp, 7)) + " " + str(contains(enemies.hp, 5));
    codes = str(index_of(enemies.code, "07")) + " " + str(index_of(enemies.code, "7"));
    bools = index_of(enemies.awake, true);
    // `pos` and `home` have the same type, but are different lists.
    structs = str(index_of(enemies.pos, Point(2, 1))) + " " + str(index_of(enemies.pos, Point(7, 7))) + " "
        + str(index_of(enemies.home, Point(7, 7))) + " " + str(contains(enemies.tag, Tag("A", 1)));
    deep = str(index_of(enemies.tag.text, "b")) + " " + str(index_of(enemies.pos.y, 1));
    function = str(find("bo")) + " " + str(find("nobody"));
    recursive = count(3);
    missing = str(index_of(nobody.name, nobody[0].name)) + " " + str(index_of(nobody.pos, nobody[0].pos));
    // The only field is everything in the struct.
    same = str(index_of(wraps.point, Point(3, 4))) + " " + str(index_of(wraps, Wrap(Point(3, 4))));
    hidden = str(has_letter(enemies[0], "A")) + " " + str(has_letter(enemies[0], "B"));
    enemies[0].name = "Cy";
    changed = str(index_of(enemies.name, "Al")) + " " + str(index_of(enemies.name, "Cy")) + " ";
    remove(enemies, 0);
    insert(enemies, 0, Enemy("Di", 1, false, Point(0, 0), Point(0, 0), Tag("d", 4), ""));
    add(enemies, Enemy("Al", 1, false, Point(0, 0), Point(0, 0), Tag("d", 4), ""));
    changed += str(index_of(enemies.name, "bo"));
}
// Another script gets a custom block of its own.
on clicked { clicks = str(find("bo")) + " " + str(index_of(enemies.pos, Point(2, 1))); }
