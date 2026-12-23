// Scripts that use the same functions at the same time do not get in each other's way.
// expect: a = 5, b = 500, c = 55, d = 21, e = 15, f = 1500, g = 243, h = 32, i = 3, j = 201, calls = 2
let calls = 0;
fn slow(num n) -> num {
    let total = 0;
    let i = 0;
    while (i < 5) { total = total + n; i = i + 1; }
    return total;
}
// Uses `slow`, so it can pause too.
fn slower(num n) -> num { let first = slow(n); let second = slow(n * 2); return first + second; }
// Calling itself lets other scripts run.
fn fib(num n) -> num { if (n < 2) { return n; } let below = fib(n - 1); return below + fib(n - 2); }
// Never pauses, so one copy is enough.
fn quick(num n) -> num { calls = calls + 1; let t = n * 2; return t + 1; }
on started { let a = slow(1); let c = fib(10); let e = slower(1); let g = pow(3, 5); let i = quick(1); }
on started { let b = slow(100); let d = fib(8); let f = slower(100); let h = pow(2, 5); let j = quick(100); }
