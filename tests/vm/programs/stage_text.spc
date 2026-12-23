// Sprites see the types of the stage's variables.
// expect: title = Game: on, cat.seen = Game, cat.mine = 1
let title = "Game";
let running = true;
let ready = 1;
//// sprite cat
ready = 0;
while (ready == 0) { }
let seen = title;
let mine = 0;
if (running) { mine = 1; }
title = join(title, ": on");
