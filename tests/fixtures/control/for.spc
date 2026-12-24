// The last part runs after the body, and calls in the middle part run again before each check.
fn limit(num n) -> num { let double = n * 2; return double; }
fn find(num wanted) -> num {
    for (let i = 0; i < 9; i = i + 1) {
        if (i == wanted) { return i; }
    }
    for (let i = 9; i > 0; i = i - 1) { return i; }
    return -1;
}
on started {
    for (let i = 0; i < limit(3); i = i + 1) {
        for (num j = i; j > 0; j = j - 1) { let k = j; }
    }
    let n = 1;
    for (n = 5; n < 100; n = limit(n)) { }
    n = find(3);
}
