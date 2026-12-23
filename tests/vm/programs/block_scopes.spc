// Blocks can reuse names, and functions can hide variables of the script and the stage.
// expect: i = 100, sum = 9, kept = 7, a = 107, deep = 321, cat.own = 5, cat.shared = 100, cat.total = 8
let i = 100;
fn f(num n) -> num {
    let before = i;
    let i = 0;
    while (i < n) { let step = 1; i = i + step; }
    return before + i;
}
// Each call has its own variables, also the ones in blocks.
fn digits(num n) -> num {
    let result = 0;
    if (n > 0) {
        let i = n;
        let below = digits(n - 1);
        let scale = 1;
        let round = 1;
        while (round < n) { scale = scale * 10; round = round + 1; }
        result = i * scale + below;
    }
    return result;
}
on started {
    let sum = 0;
    let kept = 7;
    if (sum == 0) { let j = 4; sum = sum + j; } else { let j = 50; sum = sum + j; }
    while (sum < 9) { let j = 5; sum = sum + j; }
    let a = f(7);
    let deep = digits(3);
}
//// sprite cat
fn count(num n) -> num {
    let i = 0;
    while (i < n) { i = i + 1; }
    return i;
}
on started {
    let own = count(5);
    let shared = i;
    let total = 0;
    while (total < 8) { let j = 4; total = total + j; }
}
