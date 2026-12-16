---
type: result
summary: "For a circulant Gram matrix on two interleaved classes, kernel regression on a missing point has error the inverse largest-frequency eigenvalue divided by the average inverse eigenvalue."
rigor: proved
kind: proposition
provenance: published
source: "[[perin2024neural]]"
locator: "Proposition 4"
assumes: ["[[Two interleaved classes with labels plus one and minus one]]", "[[Kernel with a circulant Gram matrix]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm, regime]
models: ["[[Kernel ridge regression]]"]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Let a dataset of $2N$ points come from two classes ordered in an interleaved manner with labels $+1$ and $-1$, and let $K$ be a kernel whose $2N\times2N$ Gram matrix on this ordered dataset is circulant ([[Two interleaved classes with labels plus one and minus one]], [[Kernel with a circulant Gram matrix]], [[Squared loss]]). The result applies to any such interleaved two-class dataset; the cyclic-orbit construction with geometrically interleaved classes is one instance of it. Perform kernel regression to predict the label at one missing point of the dataset. Then the prediction error, called the spectral error, is
$$\varepsilon=\frac{\nu_N^{-1}}{\langle\nu^{-1}\rangle},$$
where $\nu_N$ is the eigenvalue of the largest-frequency Fourier mode of the Gram matrix and $\langle\nu^{-1}\rangle$ is the average of the inverse eigenvalues over all frequencies from $-N$ to $N$.

```quote
#### Proposition 4 .

Consider a kernel function and its Gram matrix on a dataset. The dataset has an even number of points $2N$, where the data points are from two classes ordered in an interleaved manner with labels $+1$ and $-1$. Assume that the Gram matrix is circulant on this ordered dataset. Recalling that a circulant matrix is diagonalized by the Discrete Fourier Transform (DFT), kernel regression on a missing point from this dataset will result in the following error, referred to as the spectral error:

$\displaystyle\varepsilon_{s}=\frac{\lambda_{N}^{-1}}{\langle\lambda^{-1}\rangle},$

(1)

where $\lambda_{N}$ denotes the eigenvalue of the largest frequency of the Gram matrix and $\langle\lambda^{-1}\rangle$ denotes the average of the inverse eigenvalues over all frequencies (from $-N$ to $N$).
```

> [!notation]
> - $N$ — the order of the cyclic group; the dataset has $2N$ points.
> - $\varepsilon$ — the spectral error of kernel regression on a missing point.
> - $\nu$ — the eigenvalue of the Gram matrix at a Fourier frequency; $\nu_N$ is its value at the largest frequency. The source writes it as `\lambda`.

## Proof

The source proves the proposition in Appendix B by diagonalizing the circulant Gram matrix with the discrete Fourier transform and applying the representer formula for kernel regression to the missing point. Writing the kernel regression coefficients in the Fourier basis turns the prediction error at the missing point into the ratio of the inverse largest-frequency eigenvalue to the average inverse eigenvalue. The formula is extended to multiple missing points in Appendix B.1 and to any finite group in Appendix C (Theorem 15). The source then applies it to stationary kernels on two geometrically interleaved orbits and to dot-product kernels on a single cyclic orbit (Lemmas 5 and 6).
