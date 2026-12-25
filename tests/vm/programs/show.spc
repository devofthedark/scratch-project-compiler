// Displays on the stage keep showing the newest value, also after the script that shows them is done.
// expect: shown = Tom & Jerry's: hp 7|bag.items [rope map]|enemies.name [bat rat]|over true|player.pos.x 5|player.pos.y 2|score 3
struct Point { num x; num y; }
struct Player { Point pos; str name; }
struct Bag { str[] items = []; num gold = 0; }
struct Enemy { str name; num hp; }

num score = 0;
num secret = 1;
num never = 2;
bool over = false;
Player player = Player(Point(1, 2), "Ann");
Bag bag = Bag(["rope"], 5);
Enemy[] enemies = [Enemy("bat", 1), Enemy("rat", 2)];

fn reveal() { show(player.pos); enemies.name.show(); }

on started {
    show(score);
    show(secret);
    show(over);
    show(bag);
    reveal();
    score = 3;
    over = true;
    player.pos.x = 5;
    bag.items.add("map");
    hide(bag.gold);
    if (score > 5) { show(never); }
    send("hide it");
}
//// sprite Tom & Jerry's
let hp = 1;
on started {
    hp = 7;
    show(hp);
    create_clone();
}
// The display belongs to the sprite, and not to its clones.
on cloned { hp = 100; show(hp); }
on received("hide it") { hide(secret); }
