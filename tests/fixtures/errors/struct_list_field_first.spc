struct Point { num x; num y; } struct Bag { str[] items; num gold; } struct Two { Bag bag; num n = 1; } Bag bag = Bag([], 0);
Point[] all = []; on started { let a = all.x[1]; }
