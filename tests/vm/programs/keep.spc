// Kept variables only have their first value the first time. All others start again with the green flag.
// expect: runs = 3, best = 7, score = 0, names = x|a|a|a, hp = 7, cat.jumps = 13, cat.now = 1
// actions: flag, wait, key a, wait, flag, wait, flag
struct Player { num hp; str name; }
keep let runs = 0;
keep num best = 5;
keep str[] names = ["x"];
keep Player player = Player(10, "Ann");
let score = 0;
let hp = 0;
on started { runs++; player.hp--; hp = player.hp; names.add("a"); }
on key_pressed("a") { score = 7; if (score > best) { best = score; } }
//// sprite cat
keep let jumps = 10;
let now = 0;
on started { jumps++; now++; }
