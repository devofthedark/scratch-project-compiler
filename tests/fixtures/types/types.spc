fn shout(str text, bool loud) -> str {
    if (loud) { return join(text, "!"); }
    return text;
}
fn both(bool a, bool b) -> bool { return a && !b; }
on started {
    let name = "Sam";
    let over = false;
    let score = num(name) + 1;
    over = score == name;
    while (!over) { over = true; }
    if (over && true) { name = join("a", score, over); }
    if (is_num(name) != both(over, 1 == 2)) { name = shout(str(score), over); }
    if (is_num(join(name, 1))) { score = 2; }
}
