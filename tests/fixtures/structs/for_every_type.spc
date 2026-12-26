struct Pair<A, B> { A first; B second; }
struct Stack<T> { T[] items; }

Pair<num, str> best = Pair(1, "Ann");
Stack<num> stack = Stack([]);

fn push<T>(ref Stack<T> to, T item) {
    if (!contains(to.items, item)) { add(to.items, item); }
}
on started {
    push(stack, 5);
    best = Pair(best.first + 1, "Bo");
    let turned = Pair(best.second, best.first);
    say(turned);
}
