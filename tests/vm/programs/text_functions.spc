// Text functions of the library.
// expect: middle = ell, outside = hi, backwards = , first = 4, wrong_case = 0, missing = 0, whole = 1, replaced = a+b++c, overlapping = ba, nothing_old = abc, removed = bc, trimmed = [a b], only_spaces = [], numbers = true, capitals = false, order = true, parts = Ann|Bo||, letters = a|b|c, words = x AND |y, none = 1, no_letters = 0, reversed = yeh
let middle = "";
let outside = "";
let backwards = "?";
let first = 0;
let wrong_case = 1;
let missing = 1;
let whole = 0;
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
    middle = substring("hello", 2, 4);
    outside = "hi".substring(-3, 99);
    backwards = substring("hi", 2, 1);
    first = position_of("Hello", "lo");
    wrong_case = position_of("Hello", "LO");
    missing = position_of("a", "abc");
    whole = "abc".position_of("abc");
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
