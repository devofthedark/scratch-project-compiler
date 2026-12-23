// Adding is "change by", and everything else sets the variable. The position of an item is only worked out once.
let score = 0;
num[] list = [1, 2, 3];
fn next() -> num { score++; return score; }
on started {
    let i = 1;
    i++;
    i--;
    i += 2 * i;
    i -= 1.5;
    i -= score;
    i *= 1 + 2;
    i /= 2;
    i %= 5;
    score += next();
    list[0]++;
    list[i]--;
    list[i - 1] += 5;
    list[random(0, 2)] *= 2;
    list[next()] -= next();
    for (let k = 5--3; k < 10; k++) { }
}
