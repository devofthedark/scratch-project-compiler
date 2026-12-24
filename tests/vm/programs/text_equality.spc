// Texts are equal if they have the same characters, even if both look like numbers.
// expect: a = false, b = true, c = true, d = false, e = false, f = false, g = true, h = false, i = false, j = false, k = false, l = true, m = false, n = true

fn read(str s) -> str { return s; }
on started {
    let seven = "7";
    let empty = "";
    let infinity = "Infinity";
    let a = seven == "07";
    let b = seven == "7";
    let c = seven != "7.0";
    let d = "1e3" == "1000";
    let e = "0x10" == "16";
    let f = seven == " 7";
    let g = empty == "";
    let h = empty == "0";
    let i = infinity == "infinity";
    let j = "10a" == "10A";
    let k = read(seven) == read("7.");
    let l = str(1) + str(0) == str(10);
    let m = seven == empty;
    let n = is_num("07");
}
