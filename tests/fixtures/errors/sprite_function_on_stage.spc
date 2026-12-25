// stage
fn hop(num n) { change_y_by(n); }
fn hop_twice() { hop(5); hop(5); }
on started { hop_twice(); }
