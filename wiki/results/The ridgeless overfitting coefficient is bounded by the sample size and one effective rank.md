---
type: result
summary: "For every index k below the sample size n with n below k plus the first effective rank after k, the ridgeless overfitting coefficient is at most one over (1 - k/n)(1 - n/(k + r_k))."
rigor: heuristic
provenance: published
source: "[[zhou2023agnostic]]"
locator: "Theorem 8"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]"]
independent-of: [target, initialization, regime]
uses: ["[[The cost of overfitting is bounded by the overfitting coefficient]]", "[[Effective rank of a covariance]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]] with the penalty zero: the eigenvalues $\nu_1 \ge \nu_2 \ge \cdots$ of the kernel with respect to the distribution of the inputs, the effective regularization $\kappa$ that makes the shares $q_i = \nu_i / (\nu_i + \kappa)$ add up to the sample size $n$, and the overfitting coefficient $\mathcal{E}_0 = n / (n - \sum_i q_i^2)$. Let $r_k$ be the first effective rank of the spectrum after its first $k$ eigenvalues, as in [[Effective rank of a covariance]]. Then for every index $k < n$ with $n < k + r_k$,

$$\mathcal{E}_0 \le \left(1 - \frac{k}{n}\right)^{-1} \left(1 - \frac{n}{k + r_k}\right)^{-1}.$$

The bound depends on the spectrum only through one effective rank. It comes close to one when $k$ is small next to $n$ and $n$ is small next to $r_k$: a sample size between the number of the leading eigenvalues and the effective rank of the tail after them.

> [!notation]
> - $\kappa$ — the effective regularization of the omniscient risk estimate at penalty zero: the positive number for which the shares $q_i = \nu_i / (\nu_i + \kappa)$ add up to the sample size $n$.

```quote
Using the second part of equation (14), we can show a similar bound that depends $r_{k}$, which is smaller than $R_{k}$, but has a better dependence on $k$.
[...]
For any $k<n$, it holds that

$$\mathcal{E}_{0}\leq\left(1-\frac{k}{n}\right)^{-1}\left(1-\frac{n}{k+r_{k}}\right)_{+}^{-1}.$$
```

## Derivation

In the source, Theorem 8 in Appendix A.1, with its proof. Its Lemma 1 bounds the effective regularization from below, $\kappa \ge \nu_{k+1}((k + r_k)/n - 1)$. Since $\nu_i \le \nu_{k+1}$ for $i > k$, every share after the first $k$ then has $1 - q_i \ge 1 - n/(k + r_k)$. The inverse of the coefficient is $\mathcal{E}_0^{-1} = n^{-1} \sum_i q_i (1 - q_i)$, the sum over $i > k$ of the shares is at least $n - k$, and the bound follows.

## Remarks

- The source writes the eigenvalues `\lambda_i`, the effective regularization `\kappa_0` and the shares `\mathcal{L}_{i,0}`; this note writes $\nu_i$ as [[Effective rank of a covariance]] does, because the wiki's $\lambda$ is the ridge penalty, and $q_i$ as [[The cost of overfitting is bounded by the overfitting coefficient]] does. The source writes the second factor with a positive part, which makes the bound infinite when $n \ge k + r_k$; the statement above keeps to the indices where it is finite.
- The source introduces the bound as a counterpart of its Theorem 2, which has the same form with the second effective rank in place of $r_k$ and the first factor squared: the first effective rank is the smaller of the two, and the dependence on $k$ is better. [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]] uses it in its tempered case.
- The result is marked `heuristic` for the reason [[The cost of overfitting is bounded by the overfitting coefficient]] gives: the inequality is proved about the omniscient risk estimate, and what it says about kernel regression rests on the [[Gaussian design ansatz]].
