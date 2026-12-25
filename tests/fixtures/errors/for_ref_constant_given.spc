const L = [1]; fn f(num[] a) { for (ref x in a) { x = 1; } } on started { f(L); }
