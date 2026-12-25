// expect: a = 1|2|3, b = 4|5|6|7, c = 3, d = 9, e = 12, f = 5, cat.mine = 7|8, cat.sum = 15, cat.size = 3, dog.mine = 1|1, g = 2, h = 6
num[][] shared = [[1, 2], [3]];
num[] a = []; num[] b = []; let c = 0; let d = 0; let e = 0; let f = 0; let g = 0; let h = 0;
let ready = 0;
fn slow(num from, num to) -> num[] {
    num[] made = [];
    for (let i = from; i <= to; i++) { add(made, i); sleep(0.05); }
    return made;
}
fn total(num[] all) -> num { let t = 0; for (let n in all) { t += n; sleep(0); } return t; }
fn row(num r) -> num[] { return shared[r]; }
on started { a = slow(1, 3); c = length(a); while (ready == 0) { } h = total(slow(1, 3)); }
on started { b = slow(4, 7); add(shared[1], 6); sleep(0.3); d = total(shared[1]); sleep(0.5); ready = 1; }
on started { sleep(1); e = total(shared[1]) + length(shared); f = shared[2][1]; g = total(row(0)) - 1; }
//// sprite cat
num[] mine = []; let sum = 0; let size = 0;
on started { mine = slow(7, 8); sleep(0.4); add(shared, [4, 5]); sum = total(mine); let r = shared[1]; size = length(r) + 1; }
//// sprite dog
num[] mine = [];
on started { mine = pair(1); }
fn pair(num n) -> num[] { return [n, n]; }
