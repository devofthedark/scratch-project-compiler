// expect: moves = 31, last = 0
num moves = 0;
num last = 9;
fn hanoi(num n) {
    if (n == 0) { return; }
    num size = n;
    hanoi(n - 1);
    moves = moves + 1;
    hanoi(size - 1);
    last = size - n;
}
on started {
    hanoi(5);
}
