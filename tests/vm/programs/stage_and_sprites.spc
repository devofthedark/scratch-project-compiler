// Every variable has its first value again before any script starts, also the second time.
// actions: flag, wait, flag
// expect: g = 111, cat.mine = 12, dog.mine = 13
num g = 100;
//// sprite cat
fn twice(num n) -> num { num r = n + n; return r; }
on started {
    num mine = 12;
    mine = twice(3) + twice(3);
    if (mine == 12) { g = g + 1; }
}
//// sprite dog
fn twice(num n) -> num { num r = n * 2; return r; }
on started {
    num mine = twice(3) + twice(3) + 1;
    if (mine == 13) { g = g + 10; }
}
