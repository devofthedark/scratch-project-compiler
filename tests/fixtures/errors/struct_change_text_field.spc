struct A { str s; }
on started { let a = A("b"); a.s -= 1; }