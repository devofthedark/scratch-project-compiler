enum K { A, B }
on started { let k = K.A; k = K(k, K.B); }
