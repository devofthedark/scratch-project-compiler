// Built-in functions that take a list of any type. The compiler adds the ones that a script uses, for the type `T` of
// the items of its list.

fn add_all(T[] list, T[] others) {
    // The two can be the same list.
    let count = length(others);
    for (let i = 0; i < count; i++) {
        add(list, others[i]);
    }
}

fn fill(T[] list, T value, num count) {
    clear(list);
    repeat (count) {
        add(list, value);
    }
}

fn is_empty(T[] list) -> bool {
    return length(list) == 0;
}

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

// For `str(list)`, which looks like the list in a script.
fn list_as_text(T[] list) -> str {
    let result = "[";
    for (let i = 0; i < length(list); i++) {
        if (i > 0) {
            result += ", ";
        }
        result += __as_written(list[i]);
    }
    return result + "]";
}

fn reverse(T[] list) {
    let last = length(list) - 1;
    for (let i = 0; i < last; i++) {
        let item = list[i];
        list[i] = list[last];
        list[last] = item;
        last--;
    }
}

// Swaps each item with one that has not been swapped yet, so that every order is as likely (Fisher-Yates).
fn shuffle(T[] list) {
    for (let i = length(list) - 1; i > 0; i--) {
        let place = random(0, i);
        let item = list[i];
        list[i] = list[place];
        list[place] = item;
    }
}

// Without an end, this goes on to the last item that a list can have.
fn slice(T[] list, num first, num end = 200000) -> T[] {
    T[] part = [];
    for (let i = first; i < end && i < length(list); i++) {
        if (i >= 0) {
            add(part, list[i]);
        }
    }
    return part;
}

// For `sort(list.field)`. Scratch has a list for each field, and `keys` is the one to sort by. It is a part of `list`, so
// it changes together with that. Works like `sort` in `library.spc`.

fn sort_by_number(T[] list, num[] keys) {
    let gap = floor(length(list) / 2);
    while (gap > 0) {
        for (let i = gap; i < length(list); i++) {
            let item = list[i];
            let key = keys[i];
            let place = i;
            while (place >= gap && keys[place - gap] > key) {
                list[place] = list[place - gap];
                place -= gap;
            }
            list[place] = item;
        }
        gap = floor(gap / 2);
    }
}

fn sort_by_text(T[] list, str[] keys) {
    let gap = floor(length(list) / 2);
    while (gap > 0) {
        for (let i = gap; i < length(list); i++) {
            let item = list[i];
            let key = keys[i];
            let place = i;
            while (place >= gap && comes_before(key, keys[place - gap])) {
                list[place] = list[place - gap];
                place -= gap;
            }
            list[place] = item;
        }
        gap = floor(gap / 2);
    }
}

// For a list of values of an enum, which come in the order that they have there.
fn sort_enum(T[] list) {
    let gap = floor(length(list) / 2);
    while (gap > 0) {
        for (let i = gap; i < length(list); i++) {
            let item = list[i];
            let place = i;
            while (place >= gap && list[place - gap] > item) {
                list[place] = list[place - gap];
                place -= gap;
            }
            list[place] = item;
        }
        gap = floor(gap / 2);
    }
}

// The keys are values of an enum.
fn sort_by_place(T[] list, K[] keys) {
    let gap = floor(length(list) / 2);
    while (gap > 0) {
        for (let i = gap; i < length(list); i++) {
            let item = list[i];
            let key = keys[i];
            let place = i;
            while (place >= gap && keys[place - gap] > key) {
                list[place] = list[place - gap];
                place -= gap;
            }
            list[place] = item;
        }
        gap = floor(gap / 2);
    }
}
