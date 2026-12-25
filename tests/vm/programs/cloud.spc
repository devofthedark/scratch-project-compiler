// Scratch gets every change to a cloud variable, also from sprites, and what others change arrives here.
// expect: ☁ best = 41, cloud = ☁ best 12|☁ best 41, seen = 40, shown = ☁ best 41
// actions: flag, wait, cloud best 40, flag
cloud num best = 0;
let seen = 0;
let cloud = 2;
on started { show(best); seen = best; if (best == 0) { best = 10 + cloud; } }
//// sprite cat
on started { sleep(0.1); if (best > 20) { best++; } }
