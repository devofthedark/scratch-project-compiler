// Each clone gets its own values and keeps them, also if it creates another one.
// expect: sum = 666166, made = 5
struct P { num x; num y; }
enum K { slow, fast }
let sum = 0;
let made = 0;

//// sprite cat
fn spawn(num n) -> num { return n * 10; }
on started {
    for (let i = 1; i <= 3; i++) { create_clone(spawn(i), P(i, -i), K.fast); }
    create_clone(7, P(0, 0), K.slow);
}
on cloned(num number, P at, K kind) {
    if (number == 10) { create_clone(99, at, kind); }
    sleep(0.1);
    sum += number;
    if (kind == K.fast && at.x == -at.y) { made++; } else if (kind == K.slow) { made++; }
}
on cloned(num a, P b, K c) { sum += a * 1000; }
on cloned { sum += 100000; }
