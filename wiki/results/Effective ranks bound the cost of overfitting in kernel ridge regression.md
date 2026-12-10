---
type: result
summary: "A finite-sample bound on the overfitting coefficient by the effective ranks of the kernel spectrum: when the tail of the spectrum has effective rank large against the sample size, ridgeless is nearly as good as tuned ridge."
rigor: heuristic
provenance: published
source: "[[zhou2023agnostic]]"
locator: "Theorem 2"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Optimally tuned ridge penalty]]"]
independent-of: [target, initialization, regime]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]]: the same kernel, the same [[Gaussian design ansatz]], the same ridgeless fit $\hat{f}_0$ and optimally tuned ridge fit. Let the eigenvalues of the kernel with respect to the marginal distribution of the inputs be $\nu_1 \ge \nu_2 \ge \cdots$, and let the effective ranks of its spectrum be, for an index $k$,

$$r_k = \frac{\sum_{i>k} \nu_i}{\nu_{k+1}}, \qquad s_k = \frac{\left(\sum_{i>k} \nu_i\right)^2}{\sum_{i>k} \nu_i^2},$$

the two ranks that [[Effective rank of a covariance]] defines for a covariance, read here on the spectrum of the kernel. Then for every $k < n$, the overfitting coefficient satisfies

$$\mathcal{E}_0 \le \left(1 - \frac{k}{n}\right)^{-2} \left(1 - \frac{n}{s_k}\right)_+^{-1},$$

where $(x)_+ = \max(x, 0)$. In particular, if one can choose $k = o(n)$ with $s_k / n$ tending to infinity, then $\mathcal{E}_0 \to 1$ and the ridgeless fit is nearly as good as the optimally tuned ridge fit, whatever the target function is and whatever the risk of the optimally tuned model.

```quote
The effective ranks of a covariance matrix with eigenvalues $\{\lambda_{i}\}_{i=1}^{\infty}$ in descending order are defined as
$$r_{k}=\frac{\sum_{i>k}\lambda_{i}}{\lambda_{k+1}}\qquad\text{and}\qquad R_{k}:=\frac{\left(\sum_{i>k}\lambda_{i}\right)^{2}}{\sum_{i>k}\lambda_{i}^{2}}.$$
[...]
For any $k<n$, it holds that
$$\mathcal{E}_{0}\leq\left(1-\frac{k}{n}\right)^{-2}\left(1-\frac{n}{R_{k}}\right)_{+}^{-1}.$$
```

## Derivation

In the source, Section 3.1, with the closed form of the omniscient risk estimate: the bound is the statement that the tail of the spectrum can absorb the noise of the labels at almost no cost.

## Remarks

- The source writes the second effective rank as `R_k` and the first as `r_k`, as its own Definition 2 does, and its eigenvalues as `\lambda_{i}`; this note uses the wiki's $s_k$ and $\nu_i$, for the reasons [[Effective rank of a covariance]] gives. The definition is the same as that of [[Effective rank of a covariance]] applied to the spectrum of the kernel instead of to the covariance of the inputs: under the [[Gaussian design ansatz]] the feature covariance is diagonal with the eigenvalues $\nu_i$ on its diagonal, so the two ranks are those of the definition read on that spectrum.
- The condition on the index $k$ is that $k = o(n)$ while $s_k / n$ tends to infinity; the source writes the second condition with an order-of-growth symbol that the wiki's notation does not list. These are the conditions [[Effective ranks characterize benign overfitting in linear regression]] states for benign overfitting of the minimum-norm interpolant in linear regression; the source notes that they recover a version of the matching lower bound of Theorem 4 of Bartlett et al. (2020), by a different and simpler proof.
- The source gives three examples. A covariance whose eigenvalues decay like a power of the index times a logarithmic correction gives $s_k$ of order $k \log k$, and then the choice of $k$ of order $n / \sqrt{\log n}$ makes the bound tend to one. A spectrum made of a few signal directions plus a junk tail also gives a cost of overfitting that tends to one. And for isotropic features in the proportional regime, with the input dimension $d$ a fixed multiple greater than one of the sample size, the source shows that the bound gives the exact limit of the ridgeless risk, the noise variance times the ratio of the input dimension to its excess over the sample size, when the target is zero, `v_i = 0` for every $i$.
- The statement is about the limit of the overfitting coefficient, which bounds the cost of overfitting from above; see [[The cost of overfitting is bounded by the overfitting coefficient]] for what that bound says about the risk itself.