enum Size { small, big, huge }
struct Box { num weight; Size size; }
Size[] sizes = Size;
let size = Size[1];
fn grow(Size from) -> Size { return Size[(index_of(Size, from) + 1) % length(Size)]; }
on started {
    size = grow(size);
    if (size > Size.small && Size.big <= size) { say("${index_of(Size, size)} of ${length(Size)}"); }
    size = random_item(Size);
    sizes = Size;
    let boxes = [Box(1, size)];
    sort(boxes.size);
}
