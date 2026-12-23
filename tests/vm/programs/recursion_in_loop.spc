// Visits a tree whose nodes at depth d have (3 - d) children: 1, 3, 6 and 6 nodes at each depth.
// expect: nodes = 16, sum = 33
num nodes = 0;
fn visit(num depth) -> num {
    nodes = nodes + 1;
    num i = 0;
    num total = depth;
    while (i < 3 - depth) {
        num before = total;
        total = before + visit(depth + 1);
        i = i + 1;
    }
    return total;
}
on started {
    num sum = visit(0);
}
