// Values come with a message to every script that takes them, and each script has its own copy.
// expect: log = cat 5 bat|dog 5 bat|plain|cat 7 rat|dog 7 rat|plain, cat.hp = 88, dog.hp = 100, at = 2, where = 1 2 true, ticks = 3, order = 3, spoiled = 5
// actions: flag, wait, key a
struct Point { num x; num y; }
str[] log = [];
let at = 0;
let ticks = 0;
let where = "";
let order = 0;
let spoiled = 0;
fn next() -> num { order++; send("tick", order); return order; }
fn hit(num damage, str by) { send_and_wait("Hit", damage, by); }
on started {
    hit(5, "bat");
    hit(3 + 4, "r" + "at");
    // A function in the values can send messages itself, and they are all worked out before any of them is stored.
    send_and_wait("moved", Point(next(), next()), next() == 3);
}
on received("hit") { sleep(0.05); log.add("plain"); }
// Scratch starts a script over if its message comes again at once, so this only gets the last one.
on received("tick", num count) { at++; ticks = count; }
on received("moved", Point to, bool is_new) { at++; where = str(to.x) + " " + str(to.y) + " " + str(is_new); }
on key_pressed("a") { send("spoil", 5); }
on received("spoil", num value) { spoiled = value; value = 0; }
//// sprite cat
let hp = 100;
on received("hit", num damage, str by) { log.add("cat " + str(damage) + " " + by); hp -= damage; damage = 0; }
//// sprite dog
let hp = 100;
on received("hit", num amount, str who) { sleep(0.02); log.add("dog " + str(amount) + " " + who); }
