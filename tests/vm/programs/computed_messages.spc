// The name of a message can be worked out. If nothing waits for it, nothing happens. Upper and lower case do not matter.
// expect: found = one|two|two|three|three|name, count = 2
str[] found = [];
let count = 0;
fn go(str what) { send_and_wait(what); }
on started {
    for (let i = 1; i <= 4; i++) { send_and_wait("level " + str(i)); }
    go("LEVEL " + "3");
    let name = "my name";
    send_and_wait(name);
    send_and_wait("nothing " + name);
    count = 2;
}
on received("level 1") { found.add("one"); }
on received("Level 2") { found.add("two"); sleep(0.01); found.add("two"); }
on received("level 3") { found.add("three"); }
on received("my name") { found.add("name"); }
