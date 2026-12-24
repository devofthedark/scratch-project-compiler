fn ok() -> bool { let yes = true; return yes; }
on started {
    num a = 1;
    if (a > 0 && ok()) { a = 2; }
    let b = a > 0 || ok();
    let c = ok() && a > 0;
}
