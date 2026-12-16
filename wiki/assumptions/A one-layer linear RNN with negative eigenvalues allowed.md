---
type: assumption
summary: The transition of a linear recurrent network may have an eigenvalue outside the nonnegative reals, as the map that sends the entries of a gate on the unit interval to twice them minus one gives.
axis: architecture
source: "[[grazzi2025unlocking]]"
locator: "Section 4.2"
about: ["[[Memory for selective recall]]"]
review: draft
---

The transition matrix of a layer of a [[Linear recurrent network (definition)|linear recurrent network]] may carry an eigenvalue that is not a nonnegative real number. The source's modification of the models it surveys maps a gate with entries in $[0,1]$ to one with entries in $[-1,1]$, doubling the entries and subtracting one; a diagonal transition then has entries in $[-1,1]$ and a generalized Householder transition has one eigenvalue in $[-1,1]$ and the rest equal to one. The norm of the transition stays at most one, so the recurrence is still stable at long sequence lengths.

```quote
Hence, ${\bm{A}}^{-}_{\mathrm{diag}}({\bm{x}})$ has eigenvalues $2s({\bm{x}})_{i}-1\in[-1,1]$ and ${\bm{A}}^{-}_{\mathrm{GH}}({\bm{x}})$ has one eigenvalue equal to $1-2\phi({\bm{x}})\in[-1,1]$. Thus, we have extended the eigenvalues range from $[0,1]$ to $[-1,1]$. The norm of the matrix is still less than or equal to one, keeping the recurrence stable at long sequence lengths.
```

## Remarks

- This is the negation of the [[Nonnegative gate]] condition of [[sarrof2024expressive]], stated for the linear recurrent networks of [[grazzi2025unlocking]], whose transitions may be non-diagonal. The two are not the same condition: a transition with a negative diagonal entry is nonnegative-failure but still diagonal, and the source's own results separate the two.
- The source's Theorem 1 says that parity needs an eigenvalue outside the nonnegative reals at finite precision; Theorem 2 says that counting modulo $m$ for $m$ not a power of two needs a product of transitions with an eigenvalue of nonzero imaginary part. Allowing negative eigenvalues is therefore necessary for parity and not sufficient for counting.
- The source's results on products of generalized Householder matrices hold under this condition together with the spectral norm bound; see [[grazzi2025unlocking]].