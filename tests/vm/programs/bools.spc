// expect: rounds = 3, over = true, a = 1, b = 0, c = 1, d = 1, e = 1, text = over: true, flip = false, copy = true
fn flag(num n) -> bool { return n > 2; }
fn pick(bool first) -> num { if (first) { return 1; } if (!first) { return 0; } return 9; }
on started {
    let over = false;
    let rounds = 0;
    while (!over) {
        rounds = rounds + 1;
        over = flag(rounds);
    }
    let a = pick(over);
    let b = pick(!over);
    let c = pick(over && true);
    let d = pick(over == true);
    let e = pick(false == false);
    let text = "over: " + str(over);
    let flip = over == false;
    let copy = !!over;
}
