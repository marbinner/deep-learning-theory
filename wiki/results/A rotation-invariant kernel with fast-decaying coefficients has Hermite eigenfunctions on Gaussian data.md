---
type: result
summary: On centred Gaussian inputs, the eigenvalues and eigenfunctions of a dot-product kernel with fast-decaying Taylor coefficients, and of a wide Gaussian kernel, tend to a product of input variances and to Hermite polynomials.
rigor: proved
kind: theorem
provenance: published
source: "[[karkada2026predicting]]"
locator: "Theorems 1 and 2, Appendices I to K"
assumes: ["[[Centred Gaussian inputs with any positive definite covariance]]", "[[Dot-product kernel with fast-decaying level coefficients]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Hermite eigensystem]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel regression learning curves]]", "[[Spectral bias]]"]
review: draft
---

Let the inputs be Gaussian with covariance $\Sigma$ ([[Centred Gaussian inputs with any positive definite covariance]]), with eigenvalues $\gamma_1, \dots, \gamma_d$. Let $K$ be a kernel of the form $\sum_k c_k (x^\top x')^k / k!$ with $c_{k+1} \le \varepsilon\, c_k$ ([[Dot-product kernel with fast-decaying level coefficients]]). As $\varepsilon \to 0$ at fixed $\Sigma$, the eigenvalues and eigenfunctions of $K$ under the distribution of the inputs approach the [[Hermite eigensystem]] of $\Sigma$ and $(c_k)$, degree by degree: the eigenvalue that belongs to the multi-index $\alpha$ is

$$c_{|\alpha|} \prod_{i=1}^d \gamma_i^{\alpha_i} \cdot \bigl(1 + O(\varepsilon)\bigr),$$

and its eigenspace makes an angle $O(\varepsilon)$ with that of the Hermite polynomials $h_\alpha$ with the same eigenvalue. The constants in $O(\varepsilon)$ depend on the degree, and no bound holds for all degrees at once. The Gaussian kernel $\exp(-\lVert x - x' \rVert^2 / (2 s^2))$ has the same limit as its width $s$ grows, with $c_k = s^{-2k} \exp(-\operatorname{tr}(\Sigma)/s^2)$.

```quote
Let $\mu=\mathcal{N}(0,{\bm{\Sigma}})$ be a multivariate Gaussian measure with variance ${\bm{\Sigma}}\succ\mathbf{0}$ and let [...] be a dot-product kernel with coefficients $c_{\ell}\geq 0$ such that $c_{\ell+1}\leq\epsilon\cdot c_{\ell}$ for some $\epsilon>0$. Then: as $\epsilon\rightarrow 0$, $\mathsf{eigensystem}(\mu,K_{(c_{\ell})})\rightarrow\mathcal{H\mkern-1.0muE}({\bm{\Sigma}},(c_{\ell}))$ linearly in $\epsilon$.
```

> [!notation]
> - $s$ — the width of the Gaussian kernel; the source writes it `σ`.

## Proof

In the source; the exact form of the second theorem is its Theorem 7, in Appendix K. For the Gaussian kernel, Mehler's formula gives the eigensystem exactly, and the limit is taken in it (Appendix I). For the dot-product kernel, perturbation theory shows that the spectrum splits into groups of eigenvalues, one group for each polynomial degree, and that each group is determined by the term of that degree up to a small correction (Appendix J in one dimension, Appendix K in general).

## Remarks

- In the limit the kernel itself tends to a constant, because the eigenvalue of degree zero is far above the others. The theorem is about the relative size of each eigenvalue, which is what decides the order in which kernel regression learns.
- The theorem is about the kernel and the inputs only. It says nothing about training, and no target or sample enters it.
- The limit is taken at a fixed covariance and a fixed dimension. The theorem gives no bound for a kernel of ordinary width, nor for data that are not Gaussian. For those the source tests the formula by experiment ([[Learning curves of kernel regression on image data follow from the covariance and a Hermite decomposition of the target]]).
- The eigenvalue is a product, so it orders features by two things at once: their degree, and the variance of the directions that they use.
