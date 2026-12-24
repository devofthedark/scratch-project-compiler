fn shout(str text, bool loud) -> str {
    if (loud) { return text + "!"; }
    return text;
}
fn both(bool a, bool b) -> bool { return a && !b; }
on started {
    let name = "Sam";
    let over = false;
    let score = num(name) + 1;
    over = score == num(name);
    while (!over) { over = true; }
    if (over && true) { name = "a" + str(score) + str(over); }
    if (is_num(name) != both(over, 1 == 2)) { name = shout(str(score), over); }
    if (is_num(name + str(1))) { score = 2; }
}
