// expect: r = 1;2;3;5;10;apple;fig;pear;truefalse
let r = "";
fn sorted<T>(T[] list) -> T[] { if (length(list) < 2) { return list; } T[] a = []; T[] b = []; for (let i = 1; i < length(list); i++) { if (list[i] < list[0]) { add(a, list[i]); } else { add(b, list[i]); } } let out = sorted(a); add(out, list[0]); for (let x in sorted(b)) { add(out, x); } return out; }
fn even<T>(T[] l) -> bool { if (length(l) == 0) { return true; } remove(l, 0); return odd(l); }
fn odd<T>(T[] l) -> bool { if (length(l) == 0) { return false; } remove(l, 0); return even(l); }
on started { for (let x in sorted([3, 1, 2, 10, 5])) { r += str(x) + ";"; } for (let x in sorted(["pear", "apple", "fig"])) { r += x + ";"; } r += str(even([1, 2, 3, 4])) + str(even(["a"])); }
