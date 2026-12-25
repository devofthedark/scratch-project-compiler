// expect: r = 3q2zbtrue|213231|132b2om|yes213|3ab556
struct P { num x; num y; } struct E { num hp; str[] l; } enum K { a, b }
let r = "";
fn first<T>(T[] list) -> T { return list[0]; }
fn swap<T>(ref T a, ref T b) { let t = a; a = b; b = t; }
fn rev<T>(T[] list) -> T[] { T[] out = []; for (let i = length(list) - 1; i >= 0; i--) { add(out, list[i]); } return out; }
fn pick<T>(bool c, T a, T b) -> T { if (c) { return a; } return b; }
fn count<A, B>(A[] a, B[] b) -> num { return length(a) + length(b) * 10; }
fn fill<T>(T item, num n = 3) -> T[] { T[] out = []; for (let i = 0; i < n; i++) { add(out, item); } return out; }
on started {
 r = str(first([3, 4])) + first(["q"]) + str(first([P(1, 2)]).y) + first([E(1, ["z"])]).l[0] + str(first([K.b])) + str(first([true]));
 let a = 1; let b = 2; swap(a, b); r += "|" + str(a) + str(b); let p = P(1, 2); let q = P(3, 4); swap(p, q); r += str(p.x) + str(q.y);
 let nums = [1, 2, 3]; swap(nums[0], nums[2]); r += str(nums[0]) + str(nums[2]);
 let x = rev(nums); r += "|" + str(x[0]) + str(x[2]) + str(length(rev(["a", "b"]))) + rev(["a", "b"])[0]; let es = rev([E(1, ["m"]), E(2, ["n", "o"])]); r += str(es[0].hp) + es[0].l[1] + es[1].l[0];
 r += "|" + pick(true, "yes", "no") + str(pick(false, 1, 2)) + str(count(nums, ["a"]));
 let f = fill("ab"); r += "|" + str(length(f)) + f[2] + str(length(fill(P(1, 2), 5))); for (let z in rev(rev([5, 6]))) { r += str(z); }
}
