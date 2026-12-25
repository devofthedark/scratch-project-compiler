// A script's own functions with the names of the ones for lists come first, and the others still work for other types.
// expect: cut = bc, part = 1|2, turned = cba, numbers = 3|2|1, own_sum = 100, filled = 7, texts = b|a, smallest = 5
let cut = ""; let turned = ""; let own_sum = 0; let filled = 0; let smallest = 0;
num[] part = [];
num[] numbers = [1, 2, 3];
str[] texts = ["a", "b"];

fn slice(str text, num first, num last) -> str { return substring(text, first, last); }
fn reverse(str text) -> str {
    let result = "";
    for (let letter in text) { result = letter + result; }
    return result;
}
fn sum(num[] list) -> num { return 100; }
fn fill(num width, num height) { filled = width + height; }
fn min(num a, num b) -> num { return 5; }

on started {
    cut = slice("abc", 2, 3);
    part = slice(numbers, 0, 2);
    turned = reverse("abc");
    reverse(numbers);
    own_sum = sum(numbers);
    fill(3, 4);
    reverse(texts);
    smallest = min(1, 2);
}
