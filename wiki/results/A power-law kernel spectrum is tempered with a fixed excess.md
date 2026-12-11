---
type: result
summary: For ridgeless kernel regression whose spectrum decays as a power of the index, the limiting test error is the noise variance times the exponent of the power law, so it is finite and above the noise variance.
rigor: heuristic
provenance: published
source: "[[mallinar2022benign]]"
locator: "Theorem 3.1, clause 2"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Additive label noise with mean zero]]", "[[No explicit regularization]]"]
independent-of: [initialization, regime]
uses: ["[[Effective rank of a covariance]]"]
shows: ["[[Tempered overfitting]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]]: the same [[Kernel ridge regression (definition)|kernel ridge regression]] with a penalty of zero, the same [[Gaussian design ansatz]], the same [[Squared loss|squared loss]] and the same [[Additive label noise with mean zero|label noise]] of variance $\sigma^2 > 0$, with the target expanded in the eigenbasis of the kernel. Suppose that the eigenvalues of the kernel with respect to the marginal distribution of the inputs decay as a power of the index, $\nu_i = i^{-a}$ with $a > 1$, and that the target places no weight on the eigenmodes of value zero, as Assumption A.1 of the source requires. Then the limiting risk of the ridgeless fit is

$$\lim_{n \to \infty} R(\hat{f}_0) = a\,\sigma^2 .$$

The limit is finite and strictly above the noise variance $\sigma^2$ for every exponent $a > 1$, and it grows with the exponent: a spectrum that decays faster fits the noise more expensively, but never without bound. The excess risk over the noise variance is $(a-1)\sigma^2$, and it does not depend on the target function.

> [!notation]
> - $a$ — the exponent of the power law by which the kernel eigenvalues decay: the source writes it `alpha`, and $a$ is used here because `alpha` is the learning rate in this wiki.

```quote
If $\delta=0$ and $\lambda_{i}=i^{-\alpha}$ for some $\alpha>1$, then $\lim\limits_{n\rightarrow\infty}\mathcal{E}_{n}=\alpha\sigma^{2}$. [...] Theorem 3.1 can be summarized as follows: a ridge parameter or extremely slow eigendecay leads to benign fitting, powerlaw decay of eigenvalues leads to tempered overfitting, and eigenvalue decay at least as fast as $i^{-\log i}$ leads to catastrophic overfitting.
```

## Derivation

In the source, Theorem 3.1 with its clause 2 and its proof in Appendix A. The proof shows first that the asymptotic risk is dominated by the noise, so that the target coefficients drop out, and then bounds the effective regularization constant of the risk estimate between two integrals, which gives $\sum_i q_i^2 \to n(a-1)/a$ and so $\mathcal{E}_0 \to a$, where $q_i$ is the share of the eigenmode $i$ that the fit recovers, as [[The cost of overfitting is bounded by the overfitting coefficient]] writes it.

## Remarks

- The source writes the ridge penalty as `delta`, the kernel eigenvalues as `lambda_i` and the exponent as `alpha`; this note writes the penalty as [[The cost of overfitting is bounded by the overfitting coefficient|that note]] does, $\nu_i$ for the eigenvalues as [[Effective rank of a covariance]] does, and $a$ for the exponent, because the wiki's `lambda` is the ridge penalty ([[Notation for training]]) and its `alpha` the learning rate. The source states the clause for its estimate `\mathcal{E}_{n}` of the risk; the wiki's results write that estimate as the risk $R(\hat f_0)$ under the [[Gaussian design ansatz]].
- The result is marked `heuristic` for the reason [[The cost of overfitting is bounded by the overfitting coefficient]] gives: it is proved about the omniscient risk estimate, which the source derives under the [[Gaussian design ansatz]] from a statistical-physics calculation and calls nonrigorous.
- The source reads the clause as giving a factor: the kernel overfits target noise by a factor of $a - 1$ as the sample size grows. It says that the fact that this factor is bounded can be assembled from earlier results of Jacot et al. (2020), though those give no value for the constant.
- [[zhou2023agnostic]]'s Example 4 reaches the same limit from the effective-rank side: for this spectrum the ratio of the index to the first effective rank tends to $a - 1$, and [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]] puts a ratio with a finite positive limit in the tempered class.
- The source notes that the ReLU neural tangent kernel restricted to the hypersphere and the Laplace kernel have a power-law decay of this kind, and that for both the excess risk is of order $1/d$ as the dimension $d$ grows; that is a statement about the dimension of the input space, which this note does not record as a condition.
