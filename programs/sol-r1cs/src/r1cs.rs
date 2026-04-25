use crate::field::PrimeField;

pub fn mat_vec_mul<const P: u16, const ROWS: usize, const COLS: usize>(
    mat: &[[PrimeField<P>; COLS]; ROWS],
    vec: &[PrimeField<P>; COLS],
) -> [PrimeField<P>; ROWS] {
    let mut out = [PrimeField::<P>::zero(); ROWS];
    let mut row = 0;

    while row < ROWS {
        let mut acc = PrimeField::<P>::zero();
        let mut col = 0;

        while col < COLS {
            acc = acc + mat[row][col] * vec[col];
            col += 1;
        }

        out[row] = acc;
        row += 1;
    }

    out
}

pub fn evaluate_witness<const P: u16, const ROWS: usize, const COLS: usize>(
    l: &[[PrimeField<P>; COLS]; ROWS],
    r: &[[PrimeField<P>; COLS]; ROWS],
    o: &[[PrimeField<P>; COLS]; ROWS],
    w: &[PrimeField<P>; COLS],
) -> bool {
    let lw = mat_vec_mul(l, w);
    let rw = mat_vec_mul(r, w);
    let ow = mat_vec_mul(o, w);

    let mut i = 0;
    while i < ROWS {
        if lw[i] * rw[i] != ow[i] {
            return false;
        }
        i += 1;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::evaluate_witness;
    use crate::field::PrimeField;

    #[test]
    fn evaluates_satisfying_and_unsatisfying_witnesses() {
        type F19 = PrimeField<19>;

        let l = [
            [
                F19::new(0),
                F19::new(1),
                F19::new(0),
                F19::new(0),
                F19::new(0),
            ],
            [
                F19::new(0),
                F19::new(1),
                F19::new(0),
                F19::new(0),
                F19::new(0),
            ],
        ];

        let r = [
            [
                F19::new(0),
                F19::new(0),
                F19::new(1),
                F19::new(0),
                F19::new(0),
            ],
            [
                F19::new(0),
                F19::new(0),
                F19::new(0),
                F19::new(1),
                F19::new(0),
            ],
        ];

        let o = [
            [
                F19::new(1),
                F19::new(0),
                F19::new(0),
                F19::new(1),
                F19::new(0),
            ],
            [
                F19::new(0),
                F19::new(0),
                F19::new(1),
                F19::new(0),
                F19::new(2),
            ],
        ];

        let satisfying_witness = [
            F19::new(1),
            F19::new(1),
            F19::new(3),
            F19::new(2),
            F19::new(9),
        ];

        let unsatisfying_witness = [
            F19::new(1),
            F19::new(1),
            F19::new(3),
            F19::new(2),
            F19::new(8),
        ];

        assert!(evaluate_witness(&l, &r, &o, &satisfying_witness));
        assert!(!evaluate_witness(&l, &r, &o, &unsatisfying_witness));
    }
}
