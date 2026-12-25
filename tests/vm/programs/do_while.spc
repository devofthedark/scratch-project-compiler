// `do { } while (...)` runs at least once. `continue` goes on with the condition.
// expect: r = 134, once = 1, endless = kk, calls = 4
let r = "";
let once = 0;
let endless = "";
let calls = 0;
fn more() -> bool { calls++; return calls < 4; }
on started {
    let i = 0;
    do { i++; if (i == 2) { continue; } r += str(i); } while (i < 4);
    do { once++; } while (false);
    let k = 0;
    do { k++; if (k > 2) { break; } endless += "k"; } while (true);
    do { } while (more());
}
