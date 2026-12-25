// expect: r = 31123c2q|4c4
struct E { num hp; str[] l; }
let r = ""; fn cells<T>(T[][] g) -> num { let n = 0; for (let row in g) { n += length(row); } return n; } fn flat<T>(T[][] g) -> T[] { T[] out = []; for (let row in g) { for (let x in row) { add(out, x); } } return out; } fn wrap<T>(T a) -> T[][] { return [[a], [a, a]]; }
fn dup<T>(T[] l) { let n = length(l); for (let i = 0; i < n; i++) { add(l, l[i]); } }
on started { let g = [[1, 2], [3]]; r = str(cells(g)) + str(cells([["a"]])); for (let x in flat(g)) { r += str(x); } r += flat([["a", "b"], ["c"]])[2]; r += str(length(wrap(true)[1])) + str(wrap("q")[0][0]); r += "|"; let es = [E(1, ["a"]), E(2, ["b", "c"])]; dup(es); r += str(length(es)) + es[3].l[1]; let row = g[0]; dup(row); r += str(length(row)); }
