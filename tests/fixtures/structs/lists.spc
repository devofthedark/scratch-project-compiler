struct Point { num x; num y; }
struct Enemy { Point pos; str name; }
Enemy[] enemies = [Enemy(Point(1, 2), "bat"), Enemy(Point(3, 4), "rat")];
Point[] points = [];
fn around(num angle) -> Point { let size = 10; return Point(cos(angle) * size, size); }
on started {
    let i = 0;
    add(points, Point(1, 2));
    add(points, around(30));
    // The length is read before the first list grows.
    add(points, Point(length(points), length(points)));
    // Every list gets the same random position.
    insert(points, random(0, 1), enemies[i].pos);
    remove(points, points[0].y);
    remove(points, i);
    points[0] = Point(points[0].y, points[0].x);
    points[i + 1] = around(60);
    points[random(0, 1)] = around(90);
    points[1].x += 2;
    enemies[0].name += "!";
    enemies[i].pos = points[length(points) - 1];
    let enemy = enemies[random(0, 1)];
    enemy = enemies[i * 2 + 1];
    say(enemies[random(0, 1)].name);
    say(length(enemies));
    clear(enemies);
}
