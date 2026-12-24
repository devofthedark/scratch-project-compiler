struct Point { num x; num y; }
struct Player { Point pos; str name; bool alive; }
Player player = Player(Point(1, -2), "Ann", true);
on started {
    let start = Point(3, 4);
    // Both sides of a copy are read before anything changes.
    start = Point(start.y, start.x);
    player.pos = start;
    player.pos.x += 1;
    player.pos.y--;
    player.pos.y *= 2;
    player.name += "!";
    player.alive = !player.alive;
    Player other = player;
    other.pos.x = other.pos.y;
    if (other.alive) { say(other.name); }
    // Nothing needs the random number, so it is left out.
    num a = Point(random(1, 2), 5).y;
}
