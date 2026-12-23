// A script that starts over in the middle of a function leaves nothing behind.
// actions: flag, wait, click cat, steps 3, click cat, steps 5, click cat, wait
// expect: cat.sum = 55, cat.starts = 3
//// sprite cat
let starts = 0;
let sum = 0;
fn add_up(num n) -> num {
    if (n == 0) { return 0; }
    let mine = n;
    let below = add_up(n - 1);
    return below + mine;
}
on clicked { starts = starts + 1; sum = add_up(10); }
on started { let other = add_up(3); }
