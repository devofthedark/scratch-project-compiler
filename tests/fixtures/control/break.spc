// What follows a jump moves to the other half of the `if`. The variable is only used where that is not enough.
let n = 0;
fn next() -> num { n++; return n; }
on started {
    while (true) {
        if (n > 5) { break; }
        n++;
    }
    for (let i = 0; i < next(); i++) {
        if (i == 2) { continue; }
        n += i;
    }
    while (n < 9) {
        if (n == 1) {
            if (n == 2) { continue; }
            n = 3;
        }
        n = 4;
    }
    for (let i = 0; i < 3; i++) {
        if (n == 1) { n = 5; } else if (n == 2) { break; }
        while (true) { n = 6; break; }
    }
}
