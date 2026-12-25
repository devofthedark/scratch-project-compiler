num[] a = []; fn f(num[] x) { g(x); } fn g(num[] y) { f(a); } on started { f(a); }
