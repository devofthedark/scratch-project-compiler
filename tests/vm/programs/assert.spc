// expect: debug output = script.spc:16: hp is -1|4|before, ticks = 1, late = 0, cat.after = 0
// Nothing goes on after the first mistake, also in a function without screen refresh.
let hp = 5;
let ticks = 0;
let late = 0;
let asked = 0;

fn left() -> num { asked++; return hp; }

fn lose(num count) [no_refresh] {
    repeat (count) {
        hp -= 2;
        if (hp < 0) { ticks++; }
        // The text is only worked out here.
        assert(hp > -100, "never");
        assert(left() >= 0, "hp is ${hp}");
    }
    late = 1;
}

on started {
    print("before");
    hp--;
    print(hp);
    hp++;
    lose(1000);
    late = 1;
}

//// sprite cat
let after = 0;
on started { sleep(0.2); after = 1; }
