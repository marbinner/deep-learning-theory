---
type: result
summary: "Just above an index N of the kernel spectrum, the ridgeless overfitting coefficient is at least about the square root of N times the N-th eigenvalue over the tail sum after N, so it is unbounded where that ratio is."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-12"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]"]
independent-of: [target, initialization, regime]
uses: ["[[The cost of overfitting is bounded by the overfitting coefficient]]", "[[Effective rank of a covariance]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]] with the penalty zero: the eigenvalues $\nu_1 \ge \nu_2 \ge \cdots > 0$ of the kernel with respect to the distribution of the inputs, with a finite sum; the effective regularization $\kappa > 0$ that makes the shares $q_i = \nu_i / (\nu_i + \kappa)$ add up to the sample size $n$; and the overfitting coefficient $\mathcal{E}_0 = n / (n - \sum_i q_i^2)$. For an index $N \ge 1$, let $T_N = \sum_{i > N} \nu_i$ be the sum of the eigenvalues after it, and let $g$ be the smallest integer with $g^2 \ge 2 N T_N / \nu_N$. Then at the sample size $n = N + g$,

$$\mathcal{E}_0 \ge \frac{N + g}{2 g} .$$

In particular, if $N \nu_N / T_N$ is unbounded as $N$ grows, then $\mathcal{E}_0$ is unbounded along a sequence of integer sample sizes that tends to infinity: $\limsup_{n \to \infty} \mathcal{E}_0 = \infty$.

The bound is large when the tail after $N$ is light next to the eigenvalue at $N$: the sample size then exceeds $N$ by far less than $N$, and the fit interpolates with barely more samples than the directions above the drop, as least squares does at its interpolation threshold.

> [!notation]
> - $\kappa$ — the effective regularization of the omniscient risk estimate at penalty zero: the positive number for which the shares $q_i = \nu_i / (\nu_i + \kappa)$ add up to the sample size $n$.
> - $N$ — an index of the spectrum, at which it is split into the $N$ leading eigenvalues and the tail after them.
> - $T_N$ — the sum of the eigenvalues after the index $N$.
> - $g$ — the number of samples beyond $N$: the smallest integer whose square is at least $2 N T_N / \nu_N$.
> - $D$ — in the proof, what the shares of the $N$ leading eigenvalues fall short of $N$.
> - $U$ — in the proof, the sum of the shares of the tail.

## Proof

Fix $N$ and $g$ as in the statement, and let $\kappa$ be the effective regularization at $n = N + g$. Let $D = \sum_{i \le N} (1 - q_i)$ and $U = \sum_{i > N} q_i$. Since the shares add up to $n$,

$$U = n - (N - D) = g + D \ge g .$$

Every share satisfies $q_i \le \nu_i / \kappa$, so $U \le T_N / \kappa$, and with $U \ge g$ this gives $\kappa \le T_N / g$. For $i \le N$ the eigenvalue is at least $\nu_N$, so $1 - q_i = \kappa / (\nu_i + \kappa) \le \kappa / \nu_N$, and

$$D \le \frac{N \kappa}{\nu_N} \le \frac{N T_N}{g \, \nu_N} \le \frac{g}{2},$$

the last step by the choice of $g$. Since $n = \sum_i q_i$, the denominator of the coefficient is $n - \sum_i q_i^2 = \sum_i q_i (1 - q_i)$. Bounding each term by $1 - q_i$ for $i \le N$ and by $q_i$ for $i > N$,

$$n - \sum_i q_i^2 \le D + U = g + 2D \le 2 g ,$$

so $\mathcal{E}_0 \ge (N + g) / (2 g)$.

For the second claim, $g \le 1 + \sqrt{2 N T_N / \nu_N}$, so

$$\mathcal{E}_0 \ge \frac{N}{2 g} \ge \frac{1}{2/N + 2 \sqrt{2 T_N / (N \nu_N)}} .$$

Along a sequence of indices with $N \to \infty$ and $N \nu_N / T_N \to \infty$, both terms of the denominator tend to zero, and the sample sizes $N + g$ are integers that tend to infinity. $\square$

## Remarks

- The bound is a lower counterpart of [[The ridgeless overfitting coefficient is bounded by the sample size and one effective rank]], which bounds the coefficient from above at one index. In terms of the first effective rank of [[Effective rank of a covariance]], $T_N = r_N \nu_{N+1}$, so the condition reads $(N / r_N)(\nu_N / \nu_{N+1}) \to \infty$. It holds where $k / r_k \to \infty$, the catastrophic case of [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]], and also on spectra where $k / r_k$ has no limit at all: a large enough drop after the index $N$ suffices.
- The coefficient does not depend on the target. Under the [[Gaussian design ansatz]], for the zero target and label noise of variance $\sigma^2$ the estimated risk of the ridgeless fit is $\mathcal{E}_0 \sigma^2$, as [[The cost of overfitting is bounded by the overfitting coefficient]] notes, so the bound is also one on that risk.
- The statement is proved about the omniscient risk estimate. What it says about kernel regression itself rests on the [[Gaussian design ansatz]], which [[zhou2023agnostic]] and [[mallinar2022benign]] take as their starting point and which is not proved for most kernels.
- [[The decay rate of a kernel spectrum does not decide how ridgeless regression overfits]] applies the bound to two staircase spectra.
