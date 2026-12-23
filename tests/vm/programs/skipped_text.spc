// A skipped declaration leaves text empty and a bool false, even if an earlier call set them.
// expect: first = <a|true>, second = <|false>
fn f(bool set) -> str {
    if (set) { let word = "a"; let flag = true; }
    return join("<", word, "|", flag, ">");
}
let first = f(true);
let second = f(false);
