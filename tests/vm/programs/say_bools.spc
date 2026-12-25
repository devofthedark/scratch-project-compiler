// What `say` and the others show for a bool.
// expect: cat.shown = 3
//// sprite cat
let shown = 0;
on started { let n = 2; say(n > 1); think(true); say_for(n < 1, 0); shown = 3; }
