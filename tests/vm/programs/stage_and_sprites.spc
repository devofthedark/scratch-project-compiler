// Scratch starts sprites before the stage, so they wait until its variables are set.
// expect: g = 111, cat.mine = 12, dog.mine = 13
num g = 100;
num ready = 1;
//// sprite cat
num mine = 12;
fn twice(num n) -> num { num r = n + n; return r; }
while (ready == 0) { }
mine = twice(3) + twice(3);
if (mine == 12) { g = g + 1; }
//// sprite dog
fn twice(num n) -> num { num r = n * 2; return r; }
while (ready == 0) { }
num mine = twice(3) + twice(3) + 1;
if (mine == 13) { g = g + 10; }
