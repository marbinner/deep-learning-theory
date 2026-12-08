//! The little linear algebra that the figures need. A matrix is a slice of `n * n` numbers,
//! row after row.

/// Replaces the lower triangle of the symmetric matrix `a` by its Cholesky factor `L`, with
/// `a = L Lᵀ`. Returns `false`, leaving `a` in an unspecified state, when the matrix is not
/// positive definite to working precision.
pub fn cholesky(a: &mut [f64], n: usize) -> bool {
    for j in 0..n {
        let mut diagonal = a[j * n + j];
        for k in 0..j {
            diagonal -= a[j * n + k] * a[j * n + k];
        }
        if diagonal.is_nan() || diagonal <= 0.0 {
            return false;
        }
        let diagonal = diagonal.sqrt();
        a[j * n + j] = diagonal;
        let (upper, lower) = a.split_at_mut((j + 1) * n);
        let row_j = &upper[j * n..j * n + j];
        for row_i in lower.chunks_exact_mut(n) {
            let sum: f64 = row_i[..j].iter().zip(row_j).map(|(x, y)| x * y).sum();
            row_i[j] = (row_i[j] - sum) / diagonal;
        }
    }
    true
}

/// Solves `L x = b` for a lower triangular `L`, writing `x` over `b`.
pub fn solve_lower(l: &[f64], n: usize, b: &mut [f64]) {
    for i in 0..n {
        let row = &l[i * n..i * n + i];
        let mut sum = b[i];
        for k in 0..i {
            sum -= row[k] * b[k];
        }
        b[i] = sum / l[i * n + i];
    }
}

/// Solves `Lᵀ x = b` for a lower triangular `L`, writing `x` over `b`.
pub fn solve_lower_transposed(l: &[f64], n: usize, b: &mut [f64]) {
    for i in (0..n).rev() {
        let mut sum = b[i];
        for k in i + 1..n {
            sum -= l[k * n + i] * b[k];
        }
        b[i] = sum / l[i * n + i];
    }
}

/// The trace of the inverse of `L Lᵀ`, which is the sum of the squared entries of the inverse
/// of `L`.
pub fn inverse_trace(l: &[f64], n: usize) -> f64 {
    let mut column = vec![0.0; n];
    let mut total = 0.0;
    for j in 0..n {
        // Column `j` of the inverse of `L` is zero above the diagonal.
        column[j] = 1.0 / l[j * n + j];
        total += column[j] * column[j];
        for i in j + 1..n {
            let row = &l[i * n..i * n + i];
            let mut sum = 0.0;
            for k in j..i {
                sum -= row[k] * column[k];
            }
            column[i] = sum / l[i * n + i];
            total += column[i] * column[i];
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A symmetric positive definite matrix with known inverse: `[[4, 2, 0], [2, 5, 3], [0, 3, 6]]`.
    fn example() -> Vec<f64> {
        vec![4.0, 2.0, 0.0, 2.0, 5.0, 3.0, 0.0, 3.0, 6.0]
    }

    #[test]
    fn the_factor_reproduces_the_matrix() {
        let mut l = example();
        assert!(cholesky(&mut l, 3));
        for i in 0..3 {
            for j in 0..=i {
                let entry: f64 = (0..=j).map(|k| l[i * 3 + k] * l[j * 3 + k]).sum();
                assert!((entry - example()[i * 3 + j]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn systems_are_solved_and_the_trace_of_the_inverse_is_found() {
        let mut l = example();
        assert!(cholesky(&mut l, 3));
        // Solve a x = b through the two triangular systems.
        let mut x = vec![2.0, 3.0, 9.0];
        solve_lower(&l, 3, &mut x);
        solve_lower_transposed(&l, 3, &mut x);
        let a = example();
        for i in 0..3 {
            let product: f64 = (0..3).map(|k| a[i * 3 + k] * x[k]).sum();
            assert!((product - [2.0, 3.0, 9.0][i]).abs() < 1e-12);
        }
        // The determinant is 60 and the diagonal cofactors are 21, 24 and 16.
        assert!((inverse_trace(&l, 3) - 61.0 / 60.0).abs() < 1e-12);
    }

    #[test]
    fn a_matrix_that_is_not_positive_definite_is_refused() {
        let mut singular = vec![1.0, 1.0, 1.0, 1.0];
        assert!(!cholesky(&mut singular, 2));
    }
}
