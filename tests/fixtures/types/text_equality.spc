fn is_yes(str answer) -> bool { return answer == "yes"; }
on started {
    let a = "07";
    // There is no upper or lower case here, so one block is enough.
    let b = a == "7";
    let c = "" == a;
    let d = "?!" != a;
    // These take a custom block.
    let e = a != a;
    let f = "" != "" || a == "yes" && is_yes(a);
    while (a == "Yes") { a += "!"; }
    // These are known.
    let g = "A" == "a";
    let h = "A" == "A";
    let i = "07" != "7";
}
on clicked { say(str(is_yes("Yes"))); }
