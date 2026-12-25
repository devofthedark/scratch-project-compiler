// expect: starts = true true true false false false false, ends = true true true false false false false, numbers = false false true, repeated = ababab||7777, codes = 65 97 48 32 126 34 92 36 0 0 72, letters = Aa0~\, no_letters = [][][], all_codes = true, secret = Khoor/#Zruog$, plain = Hello Wide World, colors = #ff8000 #000000 #ffffff #0a0b0c #ff0080, same = true
let starts = ""; let ends = ""; let numbers = ""; let repeated = ""; let codes = ""; let letters = ""; let no_letters = "";
let all_codes = true; let secret = ""; let plain = ""; let colors = ""; let same = false;

fn shift(str text, num by) -> str {
    let result = "";
    for (let letter in text) { result += letter_from_code(code_of(letter) + by); }
    return result;
}

on started {
    let word = "Hello";
    starts = str(starts_with(word, "He")) + " " + str(starts_with(word, "")) + " " + str(starts_with(word, word)) + " "
        + str(starts_with(word, "he")) + " " + str(starts_with(word, "Hello!")) + " " + str(starts_with(word, "el")) + " "
        + str("".starts_with("a"));
    ends = str(ends_with(word, "lo")) + " " + str(ends_with(word, "")) + " " + str(ends_with(word, word)) + " "
        + str(ends_with(word, "LO")) + " " + str(ends_with(word, "oHello")) + " " + str(ends_with(word, "ell")) + " "
        + str("".ends_with("a"));
    numbers = str(starts_with("7", "07")) + " " + str(ends_with("1.0", "1")) + " " + str(ends_with("100", "00"));
    repeated = repeat_text("ab", 3) + "|" + repeat_text("ab", 0) + "|" + repeat_text("7", 4);
    codes = str(code_of("A")) + " " + str(code_of("a")) + " " + str(code_of("0")) + " " + str(code_of(" ")) + " " + str(code_of("~"))
        + " " + str(code_of("\"")) + " " + str(code_of("\\")) + " " + str(code_of("$")) + " " + str(code_of("é")) + " " + str(code_of(""))
        + " " + str(code_of("Hi"));
    letters = letter_from_code(65) + letter_from_code(97) + letter_from_code(48) + letter_from_code(126) + letter_from_code(92);
    no_letters = "[" + letter_from_code(31) + "][" + letter_from_code(127) + "][" + letter_from_code(0) + "]";
    for (let code = 32; code < 127; code++) {
        if (code_of(letter_from_code(code)) != code) { all_codes = false; }
    }
    secret = replace(shift("Hello, World!", 3), "Khoor/", "Khoor/");
    plain = shift(shift("Hello Wide World", 3), -3);
    colors = rgb(255, 128, 0) + " " + rgb(0, 0, 0) + " " + rgb(255, 255, 255) + " " + rgb(10, 11, 12) + " " + rgb(999, -5, 127.5);
    same = rgb(255, 0, 0) == "#ff0000";
}
