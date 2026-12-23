// expect: order = 1|2|3|4|5, tries = 4, skipped = 0, deep = 3|2|1|0, own = 6, found = 1
// Scripts that wait for each other, and conditions with calls in them.
num[] order = [];
num[] deep = [];
str[] names = [];
let turn = 0;
let tries = 0;
let skipped = 0;
let own = 0;
let found = 0;
fn try() -> num { tries++; return tries; }
fn never() -> bool { skipped++; return false; }
fn wait_for(num wanted) { wait_until(turn == wanted); }
// Other scripts run while this waits, and each call still has its own `left`.
fn dive(num left) -> num {
    let mine = left;
    if (left > 0) { mine += dive(left - 1); }
    wait_until(length(deep) == left);
    insert(deep, 0, left);
    return mine;
}
on started {
    wait_for(1);
    add(order, 2);
    turn = 2;
    wait_for(3);
    add(order, 4);
    turn = 4;
}
on started {
    add(order, 1);
    turn = 1;
    wait_for(2);
    add(order, 3);
    turn = 3;
    wait_until(turn == 4);
    add(order, 5);
    wait_until(try() == 4 || (tries > 9 && never()));
    own = dive(3);
}
on started {
    // Looking for a text takes a call too.
    wait_until(contains(names, "07"));
    found = 1;
}
on started {
    add(names, "7");
    sleep(0.05);
    add(names, "07");
}
