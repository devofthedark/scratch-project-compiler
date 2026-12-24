// Loops that count between written-out numbers know how often they run. The others check their condition each round.
let shared = 0;
num[] items = [];
fn power(num base) -> num {
    let result = 1;
    for (let i = 0; i < 5; i++) { result *= base; }
    return result;
}
fn deep(num n) {
    // The rest of the loop still needs its variable after the function has called itself.
    for (let i = 0; i < 2; i++) { if (n > 0) { deep(n - 1); } add(items, i); }
}
on started {
    for (let i = 0; i < 10; i++) { move_steps(5); }
    for (let i = 0; i < 10; i++) { add(items, i); }
    for (let i = 10; i >= -10; i = i - 5) { add(items, i); }
    for (let i = 1; i <= 2.5; i += 1) { if (i == 1) { continue; } add(items, i); }
    for (let i = 5; i < 5; i++) { add(items, i); }
    for (let i = 0; i < 3; i++) { }
    // The variable is still there after this one.
    let last = 0;
    for (last = 0; last < 4; last++) { move_steps(1); }
    add(items, last);
    // These do not run a fixed number of times.
    for (let i = 0; i < 9; i++) { if (length(items) > 50) { break; } }
    for (let i = 0; i < 9; i++) { if (i == 5) { i = 7; } }
    for (let i = 0; i < last; i++) { move_steps(1); }
    for (let i = 0; i < 1; i += 0.1) { move_steps(1); }
    for (shared = 0; shared < 3; shared++) { move_steps(1); }
    add(items, power(2));
    deep(1);
}
