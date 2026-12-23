// "07" and "7" are different texts, but the same to Scratch's own blocks. Each script has its own search.
str[] codes = [];
fn has(str code) -> bool { return contains(codes, code); }
on started { let a = index_of(codes, "07"); let b = contains(codes, "dog") || has("7"); }
on clicked { let a = has("8"); }
