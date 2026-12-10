---
type: result
summary: The overfitting coefficient tends to one exactly when the first index at which the effective rank reaches the sample size is a vanishing fraction of it and the effective rank there is large relative to the sample size.
rigor: heuristic
provenance: published
source: "[[zhou2023agnostic]]"
locator: "Corollary 1"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Optimally tuned ridge penalty]]"]
independent-of: [target, initialization, regime]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]]. Let $k_n$ be the first integer $k < n$ such that $n \le k + r_k$, where $r_k$ is the first effective rank of the kernel spectrum, as in [[Effective rank of a covariance]]. Then the overfitting coefficient tends to one if and only if

$$\lim_{n \to \infty} \frac{k_n}{n} = 0 \qquad \text{and} \qquad \lim_{n \to \infty} \frac{n}{s_{k_n}} = 0,$$

where $s_{k_n}$ is the second effective rank at the same index. The spectrum is allowed to change with the sample size, and the target function plays no role in the condition.

```quote
For any $n\in\mathbb{N}$, let $k_{n}$ be the first integer $k<n$ such that $n\leq k+r_{k}$. Then $\mathcal{E}_{0}\to 1$ if and only if
$$\lim_{n\to\infty}\frac{k_{n}}{n}=0\quad\text{and}\quad\lim_{n\to\infty}\frac{n}{R_{k_{n}}}=0.$$
```

## Derivation

In the source, Section 3.1: the upper bound is [[Effective ranks bound the cost of overfitting in kernel ridge regression]], Theorem 2 of the source; the lower bound is its Theorem 3, which bounds the sum of the squared learnabilities from below.

## Remarks

- The source proves the necessary and sufficient condition for the overfitting coefficient $\mathcal{E}_0$ to tend to one; via Theorem 1 this makes $\mathcal{E}_0$ an upper bound on the predicted cost of overfitting $\tilde{C}$, and when the optimally tuned ridge is consistent the source shows $\tilde{C}/\mathcal{E}_0 \to 1$, so $\mathcal{E}_0$ precisely captures $\tilde{C}$ in that case. The source proves no lower bound on $\tilde{C}$ that would make $\tilde{C} \to 1$ equivalent to the two limits in general, and any bound on the actual risks $R(\hat{f}_0)$ or `R(\hat{f}_{\delta^{*}})` depends on the target function.
- The source writes the second effective rank as `R_{k_{n}}`; this note writes $s_{k_n}$, as [[Effective ranks bound the cost of overfitting in kernel ridge regression]] does.
- The condition is stated asymptotically, but the spectrum may change with $n$; the source notes that the target function plays no role in it.