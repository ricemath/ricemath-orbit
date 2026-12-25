use ricemath_orbit::{State, propagate, covariance::state_transition_matrix};
#[test]
fn scratch() {
    let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
    let m = state_transition_matrix(s, 1.3, 1.0).unwrap();
    let h = 1e-6;
    let base = [s.r[0], s.r[1], s.r[2], s.v[0], s.v[1], s.v[2]];
    for j in 0..6 {
        let mk = |d: f64| { let mut b = base; b[j] += d; propagate(State{r:[b[0],b[1],b[2]], v:[b[3],b[4],b[5]]}, 1.3, 1.0).unwrap() };
        let (a, b) = (mk(h), mk(-h));
        let fd = [a.r[0]-b.r[0], a.r[1]-b.r[1], a.r[2]-b.r[2], a.v[0]-b.v[0], a.v[1]-b.v[1], a.v[2]-b.v[2]];
        for i in 0..6 { println!("{i}{j} stm {:.9} fd {:.9}", m[i][j], fd[i]/(2.0*h)); }
    }
}
