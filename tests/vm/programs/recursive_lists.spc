// expect: r = 1335789|122469|1335789, p = abc acb bac bca cab cba, n = 01 02 11 01 02 12 21 01 02 11 01 02 12 22
// expect: many = 1
let r = "";
let p = "";
let n = "";
num many = 0;
num[] data = [5, 3, 9, 1, 7, 3, 8];

fn sort(num[] list) {
    if (length(list) < 2) { return; }
    num[] left = [];
    num[] right = [];
    for (let i = 0; i < length(list); i++) {
        if (i < length(list) / 2) { add(left, list[i]); } else { add(right, list[i]); }
    }
    sort(left);
    sort(right);
    clear(list);
    let a = 0;
    let b = 0;
    while (a < length(left) || b < length(right)) {
        if (b >= length(right) || a < length(left) && left[a] <= right[b]) {
            add(list, left[a]);
            a++;
        } else {
            add(list, right[b]);
            b++;
        }
    }
}
fn sorted(num[] list) -> num[] {
    if (length(list) < 2) { return list; }
    num[] small = [];
    num[] big = [];
    let first = list[0];
    for (let i = 1; i < length(list); i++) {
        if (list[i] < first) { add(small, list[i]); } else { add(big, list[i]); }
    }
    num[] result = sorted(small);
    add(result, first);
    for (let x in sorted(big)) { add(result, x); }
    return result;
}
fn text(num[] list) -> str {
    let t = "";
    for (let x in list) { t += str(x); }
    return t;
}
fn permute(str[] left, str text) {
    if (length(left) == 0) { p += text + " "; }
    for (let i = 0; i < length(left); i++) {
        str[] rest = left;
        remove(rest, i);
        permute(rest, text + left[i]);
    }
}
fn loop(num d) {
    for (let x in [1, 2]) {
        if (d > 0) { loop(d - 1); }
        n += str(d) + str(x) + " ";
    }
}
fn sort_many() [no_refresh] {
    num[] numbers = [];
    for (let i = 0; i < 300; i++) { add(numbers, i * 79 % 301); }
    sort(numbers);
    many = 1;
    for (let i = 1; i < 300; i++) {
        if (numbers[i - 1] > numbers[i]) { many = 0; }
    }
}
on started {
    sort(data);
    r = text(data) + "|" + text(sorted([4, 2, 6, 1, 9, 2])) + "|" + text(sorted(data));
    permute(["a", "b", "c"], "");
    p = substring(p, 1, length(p) - 1);
    loop(2);
    n = substring(n, 1, length(n) - 1);
    sort_many();
}
