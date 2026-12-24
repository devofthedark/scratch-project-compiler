fn pause() { sleep(1); }
fn walk() -> num { pause(); return 1; }
fn count() -> num [no_refresh] {
    return 1 + walk();
}
