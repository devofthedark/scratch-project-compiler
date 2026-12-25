enum State { idle, running }
struct Point { num x; num y = 5; }
struct Player { str name; Point pos; State state; bool alive; }
struct Bag { num gold; num[] slots; Point at; }

num total;
Player player;

on started {
    num count;
    num[] list;
    Point point;
    Bag bag;
    count = point.x + point.y + length(list) + length(bag.slots) + bag.at.y;
    say(str(count) + player.name + str(player.state) + str(total));
}
