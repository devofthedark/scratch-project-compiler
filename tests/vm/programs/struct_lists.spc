// The second start gives the list outside the `on` block its first items again.
// actions: flag, wait, flag
// expect: start = bat 1 2|rat 3 4, items = 1 2|2 1|7 2|0 9, swapped = 2 1, removed = 1 2|7 2|0 9, same = 200, missing = | 0, count = 3, names = bat!|cat, sorted = 1 2|2 3|3 4|5 1, sum = 6, last = rat 13 4
struct Point { num x; num y; }
struct Enemy { Point pos; str name; }
Enemy[] enemies = [Enemy(Point(1, 2), "bat"), Enemy(Point(3, 4), "rat")];
Point[] points = [];
str start = "";
str items = "";
str swapped = "";
str removed = "";
str missing = "";
str names = "";
str sorted = "";
str last = "";
num same = 0;
num count = 0;
num sum = 0;

fn text(Point p) -> str { return str(p.x) + " " + str(p.y); }
fn all() -> str {
    let result = "";
    for (let i = 0; i < length(points); i++) {
        if (i > 0) { result += "|"; }
        result += text(points[i]);
    }
    return result;
}
fn point(num x) -> Point { let y = 2; return Point(x, y); }
fn moved(Enemy e, num dx) -> Enemy { return Enemy(Point(e.pos.x + dx, e.pos.y), e.name); }
// Changes another list than the one that is waiting for its value.
fn total(num i) -> num {
    if (i == length(points)) { return 0; }
    let p = points[i];
    let rest = total(i + 1);
    return rest + p.x;
}
fn sort() {
    for (let i = 1; i < length(points); i++) {
        let p = points[i];
        let at = i;
        while (at > 0 && points[at - 1].x > p.x) {
            points[at] = points[at - 1];
            at--;
        }
        points[at] = p;
    }
}
on started {
    start = enemies[0].name + " " + text(enemies[0].pos) + "|" + enemies[1].name + " " + text(enemies[1].pos);
    add(points, Point(1, 2));
    add(points, point(7));
    // The numbers of the list before it grows.
    add(points, Point(0, length(points) + 7));
    insert(points, 1, Point(points[0].y, points[0].x));
    items = all();
    points[0] = Point(points[0].y, points[0].x);
    swapped = text(points[0]);
    points[0] = Point(points[0].y, points[0].x);
    // Removes item 1, though the first list has changed by the time the second one does.
    remove(points, points[0].x);
    removed = all();
    missing = str(points[9].x) + "| " + str(points[9].x + 0);
    count = length(points);

    clear(points);
    for (let i = 0; i < 100; i++) { add(points, Point(i, i)); }
    // Both numbers have to come from the same item every time.
    for (let i = 0; i < 100; i++) {
        let p = points[random(0, 99)];
        if (p.x == p.y) { same++; }
        points[random(0, 99)] = Point(i, i);
        insert(points, random(0, 99), Point(i, i));
        remove(points, random(0, 99));
    }
    for (let i = 0; i < 100; i++) { if (points[i].x == points[i].y) { same++; } }

    enemies[0].name += "!";
    enemies[1] = moved(enemies[1], 10);
    last = enemies[1].name + " " + text(enemies[1].pos);
    enemies[1] = Enemy(Point(0, 0), "cat");
    names = enemies[0].name + "|" + enemies[1].name;

    clear(points);
    add(points, Point(3, 4));
    add(points, Point(1, 2));
    add(points, Point(5, 1));
    add(points, Point(2, 3));
    sort();
    sorted = all();
    remove(points, length(points) - 1);
    sum = total(0);
}
