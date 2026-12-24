on started {
    let n = 0;
    while (n < 1) { let i = 1; n = n + i; }
    while (n < 2) { let i = 2; n = n + i; }
    if (n > 5) { let i = "text"; }
}
let i = 3;
fn f() -> num {
    i = 4;
    let i = 5;
    if (i == 5) { let t = 6; } else { let t = 7; }
    return i;
}
on clicked { let result = f(); }
