num[] a = [];
fn f0(num[] x) { add(x, 1); }
fn f1(num[] x) { num[] y = []; f0(x); f0(y); }
fn f2(num[] x) { num[] y = []; f1(x); f1(y); }
fn f3(num[] x) { num[] y = []; f2(x); f2(y); }
fn f4(num[] x) { num[] y = []; f3(x); f3(y); }
fn f5(num[] x) { num[] y = []; f4(x); f4(y); }
fn f6(num[] x) { num[] y = []; f5(x); f5(y); }
fn f7(num[] x) { num[] y = []; f6(x); f6(y); }
fn f8(num[] x) { num[] y = []; f7(x); f7(y); }
fn f9(num[] x) { num[] y = []; f8(x); f8(y); }
fn f10(num[] x) { num[] y = []; f9(x); f9(y); }
fn f11(num[] x) { num[] y = []; f10(x); f10(y); }
fn f12(num[] x) { num[] y = []; f11(x); f11(y); }
fn f13(num[] x) { num[] y = []; f12(x); f12(y); }
fn f14(num[] x) { num[] y = []; f13(x); f13(y); }
fn f15(num[] x) { num[] y = []; f14(x); f14(y); }
fn f16(num[] x) { num[] y = []; f15(x); f15(y); }
fn f17(num[] x) { num[] y = []; f16(x); f16(y); }
fn f18(num[] x) { num[] y = []; f17(x); f17(y); }
fn f19(num[] x) { num[] y = []; f18(x); f18(y); }
fn f20(num[] x) { num[] y = []; f19(x); f19(y); }
on started { f20(a); }
