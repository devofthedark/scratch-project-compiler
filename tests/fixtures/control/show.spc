// A struct has a display for each value in it.
struct Point { num x; num y; }
struct Bag { str[] items; num gold; }
let score = 0;
num[] list = [];
Point[] path = [];
Bag bag = Bag([], 1);
on started {
    show(score);
    score.hide();
    show(list);
    list.hide();
    show(path);
    hide(path.y);
    show(bag);
    hide(bag.items);
}
