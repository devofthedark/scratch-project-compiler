// Recursion with a list outside the function, functions with the names of the list functions, and clones.
// actions: flag, wait
// expect: path = 3|2|1|0|0|1|2|3, total = 10, own = 5, text = true, cat.mine = 1, seen = 1|2
num[] path = [];
num[] seen = [];
let numbers = [1, 2, 3, 4];
let codes = ["1", "01"];
fn walk(num n) {
    add(path, n);
    if (n > 0) { walk(n - 1); }
    add(path, n);
}
fn sum(num from) -> num {
    if (from >= length(numbers)) { return 0; }
    return numbers[from] + sum(from + 1);
}
fn add(num a, num b) -> num { return a + b; }
fn has(num n) -> bool {
    if (n == 0) { return contains(codes, "01"); }
    return has(n - 1) && contains(codes, "01") && index_of(codes, "01") == 1;
}
on started {
    walk(3);
    let total = sum(0);
    let own = add(2, 3);
    let text = has(3);
}
//// sprite cat
let mine = [1];
on started { create_clone(); }
on cloned {
    // A clone gets its own copy of the list.
    add(mine, 2);
    add(seen, mine[0]);
    add(seen, length(mine));
    delete_clone();
}
