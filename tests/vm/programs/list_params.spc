// Functions that take lists use and change the list itself.
// expect: weak = Bo 1, weak_pet = Cy 2, a = 1|2|3|9, total = 15 60, first = 7, local = 3|2|1, sorted = 1|2|3|5|8, search = 1 -1, deep = 6, swapped = 5 6, chain = 4|4, overload = list value, same = 2, empty = 0, nested = 2 3, hidden = 1, own.found = 3, later = a|b|c, inlined = 60
struct Enemy { str name; num hp; }
Enemy[] enemies = [Enemy("Al", 5), Enemy("Bo", 1)];
Enemy[] pets = [Enemy("Cy", 2), Enemy("Di", 3)];
num[] a = [1, 2, 3];
num[] b = [10, 20, 30];
num[] sorted = [5, 3, 8, 1, 2];
num[] local = [];
num[] chain = [];
num[] none = [];
str[] later = [];
str weak = ""; str weak_pet = ""; str total = ""; num first = 0; str search = ""; num deep = 0; str swapped = "";
str overload = ""; num same = 0; num empty = 0; str nested = ""; num hidden = 0; num inlined = 0;

fn weakest(Enemy[] list) -> Enemy {
    let best = list[0];
    for (let i = 1; i < length(list); i++) {
        if (list[i].hp < best.hp) { best = list[i]; }
    }
    return best;
}
fn sum(num[] numbers) -> num {
    let result = 0;
    for (let i = 0; i < length(numbers); i++) { result += numbers[i]; }
    return result;
}
fn put(num[] list, num value) { add(list, value); }
fn reverse(num[] from, num[] to) {
    clear(to);
    for (let i = length(from) - 1; i >= 0; i -= 1) { put(to, from[i]); }
}
// Has a list of its own, and gives it to others.
fn count_down(num n, num[] result) {
    num[] up = [];
    for (let i = 1; i <= n; i++) { put(up, i); }
    reverse(up, result);
}
fn sort(num[] list, num from, num to) {
    if (from >= to) { return; }
    let pivot = list[to];
    let place = from;
    for (let i = from; i < to; i++) {
        if (list[i] < pivot) {
            let other = list[i];
            list[i] = list[place];
            list[place] = other;
            place++;
        }
    }
    list[to] = list[place];
    list[place] = pivot;
    sort(list, from, place - 1);
    sort(list, place + 1, to);
}
fn find(Enemy[] list, str name) -> num { return index_of(list.name, name); }
fn depth(num[] list, num n) -> num {
    if (n < 0) { return 0; }
    let here = list[n];
    let rest = depth(list, n - 1);
    return here + rest;
}
fn swap(num[] x, num[] y) {
    let kept = x[0];
    x[0] = y[0];
    y[0] = kept;
}
fn kind(num value) -> str { return "value"; }
fn kind(num[] value) -> str { return "list"; }
fn count(num[] x, num[] y) -> num { add(x, 1); return length(y); }
// Hides the list outside it.
fn hide(num[] a) -> num { return length(a); }
fn last(num[] list) -> num { return list[length(list) - 1]; }
fn slowly(str[] list, str text) { for (let i = 0; i < 1; i++) { sleep(0); add(list, text); } }
on started {
    let w = weakest(enemies);
    weak = w.name + " " + str(w.hp);
    let p = weakest(pets);
    weak_pet = p.name + " " + str(p.hp);
    put(a, 9);
    total = str(sum(a)) + " " + str(sum(b));
    num[] mine = [7, 8];
    first = mine[0];
    count_down(3, local);
    sort(sorted, 0, length(sorted) - 1);
    search = str(find(enemies, "Bo")) + " " + str(find(pets, "Bo"));
    deep = depth(b, 2) / 10;
    num[] x = [6]; num[] y = [5];
    swap(x, y);
    swapped = str(x[0]) + " " + str(y[0]);
    swap(x, x);
    put(chain, 4); put(chain, chain[0]);
    overload = kind(a) + " " + kind(1);
    num[] twice = [3];
    same = count(twice, twice);
    empty = sum(none);
    nested = str(sum(x) - 3) + " " + str(length(twice) + 1);
    num[] one = [1];
    hidden = hide(one);
    slowly(later, "a"); slowly(later, "b"); slowly(later, "c");
    inlined = last(b) * 2;
}
//// sprite own
// A function of the stage with a list of the sprite.
num[] numbers = [1, 2];
num found = 0;
on started { found = sum(numbers); }
