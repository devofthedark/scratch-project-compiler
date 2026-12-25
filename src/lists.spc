// Built-in functions that take a list of any type. The compiler adds the ones that a script uses, for the type `T` of
// the items of its list.

fn pop(T[] list) -> T {
    let last = list[length(list) - 1];
    remove(list, length(list) - 1);
    return last;
}

fn random_item(T[] list) -> T {
    return list[random(0, length(list) - 1)];
}

fn join(T[] list, str separator) -> str {
    let result = "";
    for (let i = 0; i < length(list); i++) {
        if (i > 0) {
            result += separator;
        }
        result += str(list[i]);
    }
    return result;
}
