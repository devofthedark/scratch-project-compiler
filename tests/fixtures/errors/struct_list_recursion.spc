struct Point { num x; num y; } struct Bag { str[] items; num gold; } struct Two { Bag bag; num n = 1; } Bag bag = Bag([], 0);
fn f(num n) { let b = Bag([], 0); if (n > 0) { f(n - 1); } }
