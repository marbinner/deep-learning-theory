---
type: assumption
summary: "The kernel evaluated on an interleaved two-class dataset has a circulant Gram matrix in the interleaved ordering."
axis: architecture
source: "[[perin2024neural]]"
locator: "Proposition 4"
review: draft
---

Let a kernel function and its Gram matrix be evaluated on a dataset of $2N$ points from two classes ordered in an interleaved manner with labels $+1$ and $-1$. Assume that the $2N\times 2N$ Gram matrix is circulant in this ordering, and recall that a circulant matrix is diagonalized by the discrete Fourier transform. The source gives stationary kernels on two geometrically interleaved cyclic orbits and dot-product kernels on a single cyclic orbit as cases in which this holds (Lemmas 5 and 6).

```quote
#### Proposition 4 .

Consider a kernel function and its Gram matrix on a dataset. The dataset has an even number of points $2N$, where the data points are from two classes ordered in an interleaved manner with labels $+1$ and $-1$. Assume that the Gram matrix is circulant on this ordered dataset. Recalling that a circulant matrix is diagonalized by the Discrete Fourier Transform (DFT), kernel regression on a missing point from this dataset will result in the following error, referred to as the spectral error:

$\displaystyle\varepsilon_{s}=\frac{\lambda_{N}^{-1}}{\langle\lambda^{-1}\rangle},$

(1)

where $\lambda_{N}$ denotes the eigenvalue of the largest frequency of the Gram matrix and $\langle\lambda^{-1}\rangle$ denotes the average of the inverse eigenvalues over all frequencies (from $-N$ to $N$).
```

> [!notation]
> - $N$ — the number of points in each of the two classes; the dataset has $2N$ points.

## Remarks

- The condition is on the Gram matrix in the interleaved ordering; reordering does not change kernel regression predictions, it only makes the Fourier diagonalization possible.
- The condition is used by [[Kernel regression on a missing point of two interleaved classes has spectral error]].
