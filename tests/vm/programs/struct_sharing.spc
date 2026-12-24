// Sprites use the structs and variables of the stage.
// expect: seen = 5 7, hits = 2, cat.mine = 5 7, dog.mine = 8, left = 3 4|5 7
struct Point { num x; num y; }
struct Player { Point pos; num hits; }
Player player = Player(Point(1, 2), 0);
Point[] path = [Point(3, 4)];
str seen = "";
str left = "";
num hits = 0;
on received("done") {
    seen = str(player.pos.x) + " " + str(player.pos.y);
    hits = player.hits;
    left = str(path[0].x) + " " + str(path[0].y) + "|" + str(path[1].x) + " " + str(path[1].y);
}
//// sprite cat
str mine = "";
fn moved(Point p, num dx, num dy) -> Point { return Point(p.x + dx, p.y + dy); }
on started {
    player.pos = moved(player.pos, 4, 5);
    player.hits++;
    add(path, player.pos);
    let here = path[length(path) - 1];
    mine = str(here.x) + " " + str(here.y);
    send("next");
}
//// sprite dog
num mine = 0;
// The same names for something else, only in this sprite.
struct Size { num width; }
on received("next") {
    let path_length = length(path);
    player.hits += Size(1).width;
    mine = player.pos.x + path[0].x;
    send("done");
}
