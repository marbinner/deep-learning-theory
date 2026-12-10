---
type: result
summary: "The cost of overfitting, the ratio of the risk of the ridgeless fit to the risk of the optimally tuned ridge fit, is bounded by the overfitting coefficient of the omniscient risk estimate, for any target."
rigor: heuristic
provenance: published
source: "[[zhou2023agnostic]]"
locator: "Theorem 1"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Optimally tuned ridge penalty]]"]
independent-of: [target, initialization, regime]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]"]
review: draft
---

Let the data be drawn independently from a distribution $\mathcal{D}$ over inputs and labels, let $K$ be a positive semi-definite kernel with RKHS $\mathcal{H}$, and let $\hat{f}_{\mathrm{pen}}$ be the [[Kernel ridge regression (definition)|kernel ridge regression]] fit with penalty $\lambda_{\mathrm{pen}}$, the minimizer of the penalized [[Squared loss|squared loss]] over $\mathcal{H}$. The ridgeless fit $\hat{f}_0$ is the limit of $\hat{f}_{\mathrm{pen}}$ as the penalty tends to zero, the minimum-norm interpolant of the training labels. Assume the [[Gaussian design ansatz]]. The **cost of overfitting** is the ratio

$$C(\mathcal{D}, n) = \frac{R(\hat{f}_0)}{\inf_{\lambda_{\mathrm{pen}} \ge 0} R(\hat{f}_{\mathrm{pen}})},$$

and its prediction under the omniscient risk estimate, $\tilde{C}(\mathcal{D}, n) = \tilde{R}(\hat{f}_0) / \inf_{\lambda_{\mathrm{pen}} \ge 0} \tilde{R}(\hat{f}_{\mathrm{pen}})$. Let $\mathcal{E}_{\lambda_{\mathrm{pen}}}$ be the overfitting coefficient of the omniscient risk estimate at that penalty, defined below equation (4) of the source, and $\mathcal{E}_0$ its value at penalty zero. Then

$$\tilde{C}(\mathcal{D}, n) \le \mathcal{E}_0 .$$

The bound depends on the data distribution only through the kernel spectrum and the sample size, not on the target function: the source shows that $\mathcal{E}_0$ is the supremum of $\tilde{C}$ over every conditional distribution of the labels given the inputs, and checks that it is attained when the target is the zero function, `v_i = 0` for every $i$.

> [!notation]
> - $q_i$ — the share of the signal of eigenmode $i$ that the fit recovers, the source's learnability of that mode.
> - $\hat{f}_{\mathrm{pen}}$ — the kernel ridge fit with penalty $\lambda_{\mathrm{pen}}$: the minimizer of the empirical squared loss plus the penalty times the squared RKHS norm. The ridgeless fit is $\hat{f}_0$.
> - $\lambda_{\mathrm{pen}}$ — the penalty of the kernel ridge fit, called `\delta` by the source; the ridgeless fit is the limit of vanishing penalty. The name keeps the wiki's $\lambda$ free for what it means elsewhere.
> - $C$ — the cost of overfitting: the ratio of the risk of the ridgeless fit to the risk of the optimally tuned ridge fit.
> - $\tilde{C}$ — the cost of overfitting as predicted by the omniscient risk estimate.
> - $\mathcal{E}_{\lambda_{\mathrm{pen}}}$ — the overfitting coefficient of the omniscient risk estimate at penalty $\lambda_{\mathrm{pen}}$: the sample size divided by the sample size less the sum over the eigenmodes of the kernel of the squared shares $q_i$.
> - $\mathcal{E}_0$ — the overfitting coefficient at penalty zero: the value of $\mathcal{E}_{\lambda_{\mathrm{pen}}}$ when the penalty is zero.

```quote
Given any data distribution $\mathcal{D}$ over $\mathcal{X}\times\mathbb{R}$ and sample size $n\in\mathbb{N}$, we define the cost of overfitting as
$$C(\mathcal{D},n):=\frac{R(\hat{f}_{0})}{\inf_{\delta\geq 0}R(\hat{f}_{\delta})},\quad\text{and its prediction based on (\ref{eqn:KRR-risk})}:\;\;\tilde{C}(\mathcal{D},n):=\frac{\tilde{R}(\hat{f}_{0})}{\inf_{\delta\geq 0}\tilde{R}(\hat{f}_{\delta})}$$
[...]
Consider $\mathcal{E}_{0}$ defined in (5) with $\delta=0$, then it holds that
$$\tilde{C}(\mathcal{D},n)\leq\mathcal{E}_{0}.$$
```

## Derivation

In the source, Section 3: the risk of the optimally tuned fit under the omniscient estimate is at least the noiseless part of the risk of the ridgeless fit, because the squared factor $(1 - q_i)^2$ of a mode decreases as the penalty decreases; the ratio follows by dividing by that part.

## Remarks

- The source writes the penalty as `\delta` and the fit as `\hat{f}_{\delta}`; this note writes `\lambda_{\mathrm{pen}}` and `\hat{f}_{\mathrm{pen}}`, because the wiki's $\lambda$ is the ridge penalty ([[Notation for training]]) and the letter the source uses for the penalty names a failure probability elsewhere in the wiki. The source also writes the share of a mode that the fit recovers as `\mathcal{L}_{i,\delta}`; this note writes it $q_i$, because $\mathcal{L}$ is the training objective in this wiki. Its kernel eigenvalues `\lambda_{i}` are those of [[Effective rank of a covariance]], and its eigenfunctions `\phi_{i}` the eigenfunctions of the [[neural tangent kernel]] of [[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]].
- The bound is proved about the omniscient risk estimate $\tilde R$, not about the risk $R$ itself: the source derives $\tilde R$ from the closed-form risk estimates of Hastie et al. (2019), Wu & Xu (2020), Jacot et al. (2020), Canatar et al. (2021), Loureiro et al. (2021), Mel & Ganguli (2021) and Richards et al. (2021), all under the [[Gaussian design ansatz]], and writes the estimate with an approximate sign, which it makes an equivalence in an asymptotic limit in which the sample size and the number of eigenmodes in a given eigenvalue range both grow proportionally large. That is why this note is marked `heuristic`.
- The bound is target-free in the strong sense the source states: $\mathcal{E}_0$ is the supremum of $\tilde{C}$ over every conditional distribution of the labels given the inputs, and the source checks that it is attained when the target is the zero function, `v_i = 0` for every $i$. When the optimally tuned ridge is consistent, $\mathcal{E}_0$ precisely captures the cost of overfitting.
- The same argument bounds the cost of overfitting of any ridge fit with a penalty below the optimal one: the source states that the risk of a fit at any such penalty is at most $\mathcal{E}_0$ times the risk of the optimally tuned fit.