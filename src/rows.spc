// How to change a list of lists. Scratch has none, so one list has the items of all rows, and another one says for each
// row how many items there are up to its end. The compiler adds the functions that a script needs, for the type `T` of
// its items. The editor shows their names with spaces.
//
// Before the first row, `ends` has no item. Adding 0 turns that into a number.

fn copy_row(T[] items, num[] ends, num row, T[] copy) {
    clear(copy);
    for (let i = 0 + ends[row - 1]; i < ends[row]; i++) { add(copy, items[i]); }
}

fn add_row(T[] items, num[] ends, T[] row) {
    for (let i = 0; i < length(row); i++) { add(items, row[i]); }
    add(ends, length(items));
}

fn insert_row(T[] items, num[] ends, num row, T[] added) {
    if (row >= 0 && row <= length(ends)) {
        let start = 0 + ends[row - 1];
        for (let i = 0; i < length(added); i++) { insert(items, start + i, added[i]); }
        insert(ends, row, start);
        for (let i = row; i < length(ends); i++) { ends[i] += length(added); }
    }
}

fn replace_row(T[] items, num[] ends, num row, T[] other) {
    if (row >= 0 && row < length(ends)) {
        let start = 0 + ends[row - 1];
        let old = ends[row] - start;
        for (let i = 0; i < length(other); i++) {
            if (i < old) { items[start + i] = other[i]; } else { insert(items, start + i, other[i]); }
        }
        for (let i = length(other); i < old; i++) { remove(items, start + length(other)); }
        if (length(other) != old) {
            for (let i = row; i < length(ends); i++) { ends[i] += length(other) - old; }
        }
    }
}

fn clear_row(T[] items, num[] ends, num row) {
    if (row >= 0 && row < length(ends)) {
        let start = 0 + ends[row - 1];
        let old = ends[row] - start;
        for (let i = 0; i < old; i++) { remove(items, start); }
        for (let i = row; i < length(ends); i++) { ends[i] -= old; }
    }
}

fn remove_row(T[] items, num[] ends, num row) {
    if (row >= 0 && row < length(ends)) {
        let start = 0 + ends[row - 1];
        let old = ends[row] - start;
        for (let i = 0; i < old; i++) { remove(items, start); }
        remove(ends, row);
        for (let i = row; i < length(ends); i++) { ends[i] -= old; }
    }
}

fn add_to_row(T[] items, num[] ends, num row, T value) {
    if (row >= 0 && row < length(ends)) {
        insert(items, ends[row], value);
        for (let i = row; i < length(ends); i++) { ends[i]++; }
    }
}

fn insert_into_row(T[] items, num[] ends, num row, num column, T value) {
    if (row >= 0 && row < length(ends)) {
        let start = 0 + ends[row - 1];
        if (column >= 0 && column <= ends[row] - start) {
            insert(items, start + column, value);
            for (let i = row; i < length(ends); i++) { ends[i]++; }
        }
    }
}

fn remove_from_row(T[] items, num[] ends, num row, num column) {
    if (row >= 0 && row < length(ends)) {
        let start = 0 + ends[row - 1];
        if (column >= 0 && column < ends[row] - start) {
            remove(items, start + column);
            for (let i = row; i < length(ends); i++) { ends[i]--; }
        }
    }
}
