// expect: generic = 7 7, texts = z z, all = 5:1-5:1-, deep = 1 2 3 4, mine = 3 3, copy = 1 1, labeled = 9 9 3, chosen = low high, back = 0 1 2, sorted = 1 2 3
struct Bag { num gold; num[] slots; }
let generic = "";
let texts = "";
let all = "";
let deep = "";
let mine = "";
let copy = "";
let labeled = "";
let chosen = "";
let back = "";
let sorted = "";
let bags = [Bag(1, [1]), Bag(2, [2])];
let items = [1, 2, 3, 4];

fn set_all<T>(T[] list, T to) { for (ref item in list) { item = to; } }
fn reset(Bag[] list) { for (ref bag in list) { bag = Bag(5, [0]); } }
fn count_up(num[] list, num depth) {
    if (depth == 0) { return; }
    for (let i, ref item in list) { if (i == depth - 1) { item = depth; count_up(list, depth - 1); } }
}
fn hide_name(num[] list) -> str {
    for (ref item in list) { let items = 3; item = items; }
    return join(list, " ");
}

on started {
    let nums = [1, 2];
    set_all(nums, 7);
    generic = join(nums, " ");
    let words = ["a", "b"];
    set_all(words, "z");
    texts = join(words, " ");
    reset(bags);
    for (let bag in bags) { all += str(bag.gold) + ":" + str(length(bag.slots)) + "-"; }
    fill(items, 0, 4);
    count_up(items, 4);
    deep = join(items, " ");
    mine = hide_name(nums);
    let ones = [1, 1];
    for (ref one in ones) { let old = one; one = 5; one = old; }
    copy = join(ones, " ");
    let three = [1, 2, 3];
    outer: for (ref a in three) {
        for (ref b in three) { if (b == 3) { break outer; } if (b < 9) { b = 9; continue outer; } }
    }
    labeled = join(three, " ");
    let names = ["", ""];
    for (let i, ref name in names) { name = switch (i) { case 0 { "low" } else { "high" } }; }
    chosen = join(names, " ");
    for (let i, ref n in three) { n = i; }
    back = join(three, " ");
    for (ref n in three) { n++; }
    sort(three);
    sorted = join(three, " ");
}
