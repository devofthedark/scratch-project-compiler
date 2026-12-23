// Scratch changes the order of its scripts when a sprite moves to the front. Variables still come first.
// actions: flag, wait, flag, wait, flag
// expect: level = 11, cat.seen = 1, dog.seen = 1, cat.lives = 2, dog.name = Rex!
let level = 1;
on received("done") { level = level + 5; }
//// sprite cat
let lives = 3;
let seen = 0;
on started { seen = level; lives = lives - 1; go_to_front(); sleep(0); send("done"); }
//// sprite dog
let name = "Rex";
let seen = 0;
on started { seen = level; name = join(name, "!"); go_to_front(); sleep(0); sleep(0); sleep(0); send("done"); }
