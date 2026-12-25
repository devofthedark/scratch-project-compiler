// Functions for every type can use the values of an enum too.
// expect: names = low|mid|high and red|blue, counts = 3 2, next = mid low blue red, largest = high blue 7, read = high low blue, lists = 3 low.mid.high. 2 1.2., rest = mid high, cat.own_names = low|mid|high and full|empty, cat.own_next = empty full
enum Level { low, mid, high }
enum Color { red, blue }
let names = ""; let counts = ""; let next = ""; let largest = ""; let read = ""; let lists = ""; let rest = "";
fn all_names<T>(T example) -> str {
    let result = "";
    for (let value in T) {
        if (result != "") { result += "|"; }
        result += str(value);
    }
    return result;
}
fn count<T>(T example) -> num { return length(T); }
fn following<T>(T value) -> T { return T[(index_of(T, value) + 1) % length(T)]; }
fn larger<T>(T a, T b) -> T { return a > b ? a : b; }
fn parse<T>(str text, T other) -> T { return T(text, other); }
fn listed<T>(T[] values) -> str {
    let result = "${length(values)} ";
    for (let value in values) { result += str(value) + "."; }
    return result;
}
fn above<T>(T value) -> str {
    let result = "";
    for (let other in T) { if (other > value) { result += str(other) + " "; } }
    return trim(result);
}
on started {
    names = all_names(Level.low) + " and " + all_names(Color.red);
    counts = "${count(Level.low)} ${count(Color.red)}";
    next = "${following(Level.low)} ${following(Level.high)} ${following(Color.red)} ${following(Color.blue)}";
    largest = "${larger(Level.high, Level.mid)} ${larger(Color.red, Color.blue)} ${larger(3, 7)}";
    let word = "HIGH";
    read = "${parse(word, Level.low)} ${parse("no", Level.low)} ${parse("blue", Color.red)}";
    lists = listed(Level) + " " + listed([1, 2]);
    rest = above(Level.low);
}
//// sprite cat
enum Power { full, empty }
let own_names = ""; let own_next = "";
on started {
    own_names = all_names(Level.mid) + " and " + all_names(Power.full);
    own_next = "${following(Power.full)} ${following(Power.empty)}";
}
