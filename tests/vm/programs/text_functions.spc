// Text functions of the library.
// expect: middle = ell, outside = hi, backwards = , first = 3, wrong_case = -1, missing = -1, whole = 0, found_again = true, no_part = 0, tail = lo, initial = H, before = [], after = [], replaced = a+b++c, overlapping = ba, nothing_old = abc, removed = bc, trimmed = [a b], only_spaces = [], numbers = true, capitals = false, order = true, parts = Ann|Bo||, letters = a|b|c, words = x AND |y, none = 1, no_letters = 0, reversed = yeh
let middle = "";
let outside = "";
let backwards = "?";
let first = 0;
let wrong_case = 1;
let missing = 1;
let whole = 1;
let found_again = false;
let no_part = 1;
let tail = "";
let initial = "";
let before = "";
let after = "";
let replaced = "";
let overlapping = "";
let nothing_old = "";
let removed = "";
let trimmed = "";
let only_spaces = "";
let numbers = false;
let capitals = true;
let order = false;
str[] parts = [];
str[] letters = [];
str[] words = [];
let none = 0;
let no_letters = 1;
let reversed = "";

on started {
    middle = substring("hello", 1, 4);
    outside = "hi".substring(-3, 99);
    backwards = substring("hi", 2, 1);
    first = position_of("Hello", "lo");
    wrong_case = position_of("Hello", "LO");
    missing = position_of("a", "abc");
    whole = "abc".position_of("abc");
    // All of these count like `word[0]` does.
    let word = "Hello";
    found_again = word[position_of(word, "e")] == "e" && letter_of(position_of(word, "e"), word) == "e";
    no_part = position_of("abc", "");
    tail = substring(word, first, length(word));
    initial = letter_of(0, word);
    before = "[" + letter_of(-1, word) + "]";
    after = "[" + letter_of(length(word), word) + "]";
    replaced = replace("a-b--c", "-", "+");
    overlapping = replace("aaa", "aa", "b");
    nothing_old = replace("abc", "", "x");
    removed = replace("Abc", "A", "");
    trimmed = "[" + trim("\t a b\r\n ") + "]";
    only_spaces = "[" + trim("   ") + "]";
    // As text, and not as numbers.
    numbers = comes_before("10", "9");
    capitals = comes_before("A", "a");
    order = comes_before("Bo", "cy");
    parts = split("Ann,Bo,,", ",");
    letters = split("abc", "");
    words = "x AND  and y".split(" and ");
    none = length(split("", ","));
    no_letters = length(split("", ""));
    for (let letter in split("hey", "")) { reversed = letter + reversed; }
}
