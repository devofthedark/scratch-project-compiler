// Two scripts that are in the middle of the same function do not change each other's lists.
// expect: r = 12345, q = 125789, both = 2
let r = "";
let q = "";
num both = 0;
fn sort(num[] list) {
    if (length(list) < 2) { return; }
    num[] small = [];
    num[] big = [];
    let first = list[0];
    for (let i = 1; i < length(list); i++) {
        if (list[i] < first) { add(small, list[i]); } else { add(big, list[i]); }
    }
    sleep(0.01);
    sort(small);
    sort(big);
    clear(list);
    for (let x in small) { add(list, x); }
    add(list, first);
    for (let x in big) { add(list, x); }
}
on started {
    let a = [3, 1, 2, 5, 4];
    sort(a);
    for (let x in a) { r += str(x); }
    both++;
}
on started {
    let a = [9, 1, 7, 5, 8, 2];
    sort(a);
    for (let x in a) { q += str(x); }
    both++;
}
