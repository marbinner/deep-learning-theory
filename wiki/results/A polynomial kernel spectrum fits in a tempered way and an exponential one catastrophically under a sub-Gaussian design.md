---
type: result
summary: "Under a sub-Gaussian design with independent features, a polynomially decaying kernel spectrum gives the ridgeless fit a constant test error, and an exponentially decaying one a test error at least a constant times the sample size."
rigor: proved
kind: theorem
provenance: published
source: "[[cheng2024characterizing]]"
locator: "Theorem 4.2"
assumes: ["[[Sub-Gaussian kernel features]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Additive label noise with mean zero]]", "[[No explicit regularization]]", "[[More parameters than samples]]"]
independent-of: [initialization]
supports: ["[[A spectrum that decays slower than every power law fits benignly]]"]
shows: ["[[Tempered overfitting]]", "[[Catastrophic overfitting]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]"]
review: draft
---

> [!notation]
> - $N$ — the number of training examples; the source writes it with a capital letter.
> - $M$ — the finite feature dimension of the kernel; the source writes it with a capital letter.
> - $a$ — the exponent of a polynomial eigenvalue decay $\nu_k = \Theta_k(k^{-1-a})$, $a > 0$: the form the source's appendix takes in its Lemma A.4, as [[barzilai2023generalization]] does for its nearly tempered result. The source's Theorem 4.2 itself says only that the eigenvalues decay polynomially or exponentially.
> - $\nu_k$ — the $k$-th largest eigenvalue of the kernel, indexed in decreasing order; the source writes it with a Greek lambda, as this wiki's $\lambda$ is the ridge penalty.
> - $\mathcal{R}$ — the test error: the mean squared error between the target function and the norm-minimizing interpolant at a random test point, averaging out the noise in the dataset.
> - $C$ — the constant of Theorem 4.2, independent of the feature dimension and the sample size.
> - $\varepsilon_i$ — the label noise on the $i$-th training example, a draw from a centered sub-Gaussian random variable of variance $\sigma^2$.
> - $\mathbf{K}$ — the kernel matrix of the training sample, with entries the kernel evaluated at pairs of training inputs.
> - $P$ — in the source's Theorem 4.3, the random variable in the lower bound $s_{\min}(\mathbf{K}) \ge P N \nu_N$ on the smallest singular value of the kernel matrix, which can vanish for dependent features.
> - $s_{\min}(\mathbf{K})$ — the smallest singular value of the kernel matrix $\mathbf{K}$ of the training sample.

Keep the source's setup. The kernel has a reproducing kernel Hilbert space of finite feature dimension $M$, and the labels are $y_{i}=f^{\star}(x_{i})+\varepsilon_{i}$, where $f^{\star}$ is the target function and the $\varepsilon_{i}$ are draws from a centered sub-Gaussian random variable of variance $\sigma^2 > 0$ (the source's Section 2.2 and its equation (1)). Take the kernel ridge regression problem with the penalty zero (Assumption 3.1), so that the fit is the norm-minimizing interpolant of the training labels, and suppose the feature dimension is at least an integer constant times the sample size (Assumption 3.1), under the [[Sub-Gaussian kernel features|sub-Gaussian design]] with independent features (Assumption 3.3), which the source takes in the sense that the distributions of the regressor and of the target at a random test point are those of the ridgeless fit and of the target evaluated at i.i.d. draws of the design (the paragraph between the statement and the conclusion of Theorem 4.2). The test error $\mathcal{R}$ is the mean squared error between the target function and the interpolant at a random test point, averaging out the noise in the dataset. Then there is a constant $C \in (0,1)$, independent of the feature dimension and the sample size, such that with high probability:

- if the eigenvalues decay polynomially, the test error is between $C$ and $C^{-1}$: overfitting is **tempered**;
- if they decay exponentially, the test error is at least $CN$: overfitting is **catastrophic**.

```quote
#### Theorem 4.2 (Overfitting with Polynomial and Exponential Eigen-Decay) .

Suppose the interpolation assumption (Assumption 3.1) and the sub-Gaussian design assumption (Assumption (Assumption 3.3)) hold.
[...]
Then there exists a constant $C\in(0,1)$ independent of $M,N$, such that with high probability, the followings hold:
[...]
if $\lambda_{k}$’s decays polynomially, then $C\leq\mathcal{R}\leq C^{-1}$. In other words, a kernel with polynomial decay exhibits tempered overfitting.
[...]
if $\lambda_{k}$’s decays exponentially, then $\mathcal{R}\geq CN$. In other words, a kernel with polynomial decay exhibits catastrophic overfitting.
```

## Proof

The source proves it in Corollary A.9.1 and Theorem A.10 of its appendix: an upper bound on the test error from the condition-number bound of its Theorem 4.1 together with the upper bound of [[tsigler2022benign]], and the matching lower bound from the same paper. The appendix proves the tempered clause for the exact form $\nu_k=\Theta_k(k^{-1-a})$, $a>0$ (Lemma A.4), and proves the catastrophic clause under the Gaussian design assumption (Assumption 3.4, Theorem A.10), not under the sub-Gaussian one: the statement of Theorem 4.2 gives the sub-Gaussian design for both clauses, but its appendix proof of the exponential clause assumes 3.4.

## Remarks

- The two clauses are the middle and the worst clause of [[A spectrum that decays slower than every power law fits benignly]]: the polynomial spectrum is tempered and the exponential one, which decays faster than every power law, catastrophic. The source itself places its result against the earlier work: the tempered overfitting of a polynomial spectrum was reported under the Gaussian design assumption of Mallinar et al. (2022) and the papers it cites, and the source replaces it with the more general sub-Gaussian design (lines 293-294 of the source). This wiki's [[Gaussian design ansatz]] is a different note, from a different source, and the source never compares its Assumption 3.3 to it; the reading that the two clauses of the conjecture therefore carry from the Gaussian design to the wider sub-Gaussian one is this wiki's, not the paper's. The conjecture's setup keeps the feature dimension infinite; the source shows that for each fixed sample of size $N$ a truncation level $M$ large enough makes the decay of the variance of the truncated kernel of the same magnitude as the original one, $|\mathcal{V}-\mathcal{V}(M)|\leq 3\mathcal{V}(M)+\sigma^2/N$ (Proposition A.12), so the source says the variance of the finite-rank kernel has the same overfitting behaviour as the variance of the original one (the source's Proposition A.12 and the lines after it, on the finite-rank approximation of the variance; it says nothing here about the bias).
- The benign clause is out of the source's scope: no natural kernel is known with a spectrum that decays slower than every power law, and the paper says so.
- The source's proof of the tempered clause needs the features to be independent: with dependent sub-Gaussian features the random variable $P$ in its lower bound $s_{\min}(\mathbf{K})\geq PN\lambda_N$ can vanish as the sample size grows, rendering the bound vacuous (Theorem 4.3 and the lines after it), and its experiments exhibit both tempered and catastrophic overfitting for kernels with polynomial eigen-decay and dependent features, among them the ReLU neural tangent kernel (Figure 2). The source concludes that the condition $s_{\min}(\mathbf{K})\approx\lambda_N$ is sufficient but not necessary for tempered overfitting: its Figure 7 shows the Laplacian kernel tempered while its smallest singular value vanishes.
- [[barzilai2023generalization]] reaches a related conclusion without any design assumption on the features: for polynomially decaying spectra in fixed dimension, and a target whose coefficients decay like a power of the index with an exponent larger than the decay's, the bias tends to zero and the variance is at most $\sigma^2 \tilde O(n^{2a})$, nearly tempered overfitting; the paper exhibits a Gaussian process kernel of a 3-layer network whose variance appears to diverge, which it says suggests that earlier bounds of $\sigma^2\cdot O(1)$ may be over-optimistic for common kernels. Here $a > 0$ is the exponent of the decay $\nu_i \approx i^{-1-a}$, as declared in [[barzilai2023generalization]].