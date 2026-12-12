---
type: result
summary: "For a kernel spectrum that varies regularly with index -a, a at least one, the ridgeless overfitting coefficient tends to a, and under rapid variation to infinity: benign at a = 1, tempered above, catastrophic under rapid decay."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-12"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[No explicit regularization]]"]
independent-of: [target, initialization, regime]
uses: ["[[The cost of overfitting is bounded by the overfitting coefficient]]", "[[Effective rank of a covariance]]"]
proof-uses: ["[[Benign, tempered and catastrophic overfitting are separated by the effective ranks]]"]
supports: ["[[A spectrum that decays slower than every power law fits benignly]]"]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]", "[[Tempered and catastrophic overfitting]]", "[[Benign overfitting]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]] with the penalty zero, for a kernel whose eigenvalues $\nu_1 \ge \nu_2 \ge \cdots > 0$ are all positive, do not change with the sample size and have a finite sum. Say that the spectrum **varies regularly with index** $-a$ if $\nu_{\lceil u k \rceil} / \nu_k \to u^{-a}$ as $k \to \infty$ for every $u > 0$, and that it **varies rapidly** if $\nu_{\lceil u k \rceil} / \nu_k \to 0$ for every $u > 1$. Then, as the sample size $n$ tends to infinity:

- if the spectrum varies regularly with index $-a$ for some $a \ge 1$, then $\mathcal{E}_0 \to a$: overfitting is benign when $a = 1$ and tempered when $a > 1$;
- if it varies rapidly, then $\mathcal{E}_0 \to \infty$: overfitting is catastrophic.

The three classes are those of the heuristic in [[A spectrum that decays slower than every power law fits benignly]], for spectra that decay in a regular way, and the limit is the one that Theorem 3.1 of [[mallinar2022benign]] finds for the exact power law $i^{-a}$: it depends on the spectrum only through its index. Spectra that from some index on equal $i^{-1} (\log i)^{-b}$ with $b > 1$, $i^{-a} (\log i)^{b}$ with $a > 1$ and any $b$, and $i^{-\log i}$ or $\mathrm{e}^{-i}$ are examples of the three classes. For spectra that are not regular the heuristic fails, as [[The decay rate of a kernel spectrum does not decide how ridgeless regression overfits]] shows.

> [!notation]
> - $u$ — in the definitions and the proof, the factor by which an index is multiplied.
> - $\rho_i$ — in the proof, the ratio $\nu_i / \kappa$ of an eigenvalue to the effective regularization.
> - $\omega$ — in the proof, the variable of integration: an index divided by $k$.
> - $M$ — in the proof, the number of doublings of the index that the head of the tail spans.
> - $J$ — in the proof, an index beyond which a ratio of eigenvalues is within the bound that the proof fixes.
> - $\delta$ — in the proof, a margin below $a - 1$.
> - $\beta$ — in the proof, a small positive number.
> - $Q$ — in the proof, the number of blocks into which the head of the tail is cut; $u^Q = 2^M$.

## Proof

**Preliminaries.** Since the shares add up to $n$, the coefficient is $\mathcal{E}_0 = \sum_i q_i / \sum_i q_i (1 - q_i)$. Since $n = \sum_i q_i \le \sum_i \nu_i / \kappa$, the effective regularization satisfies $\kappa \le \sum_i \nu_i / n \to 0$. Under regular variation, neighbouring eigenvalues become equal: for every $u > 1$ the index $k + 1$ is at most $\lceil u k \rceil$, so $1 \ge \nu_{k+1} / \nu_k \ge \nu_{\lceil u k \rceil} / \nu_k \to u^{-a}$, and letting $u \downarrow 1$ gives $\nu_{k+1} / \nu_k \to 1$. Write $T_k = \sum_{i > k} \nu_i$, so that the first effective rank of [[Effective rank of a covariance]] is $r_k = T_k / \nu_{k+1}$.

**Index $-a$ with $a > 1$: the limit is $a$.** Once $\kappa < \nu_1$, let $k$ be the largest index with $\nu_k \ge \kappa$; it tends to infinity as $\kappa \to 0$, because every eigenvalue is positive. Since $\nu_{k+1} < \kappa \le \nu_k$ and neighbouring eigenvalues become equal, $\nu_k / \kappa \to 1$. With $\rho_i = \nu_i / \kappa$, the shares are $q_i = \rho_i / (1 + \rho_i)$ and $q_i (1 - q_i) = \rho_i / (1 + \rho_i)^2$. A sum over the indices is the integral of a step function:

$$\frac{1}{k} \sum_{i \ge 1} \frac{\rho_i}{1 + \rho_i} = \int_0^\infty \frac{\rho_{\lceil \omega k \rceil}}{1 + \rho_{\lceil \omega k \rceil}} \, \mathrm{d}\omega , \qquad \frac{1}{k} \sum_{i \ge 1} \frac{\rho_i}{(1 + \rho_i)^2} = \int_0^\infty \frac{\rho_{\lceil \omega k \rceil}}{(1 + \rho_{\lceil \omega k \rceil})^2} \, \mathrm{d}\omega .$$

For every $\omega > 0$, $\rho_{\lceil \omega k \rceil} = (\nu_{\lceil \omega k \rceil} / \nu_k)(\nu_k / \kappa) \to \omega^{-a}$. The integrands are dominated by a function that does not depend on $k$. On $(0, 1]$ both are at most one. On $(1, \infty)$ both are at most $\rho_{\lceil \omega k \rceil}$; let $\delta = (a - 1)/2$ and take $J$ with $\nu_{2j} \le 2^{-(a - \delta)} \nu_j$ for all $j \ge J$, which exists because $\nu_{2j} / \nu_j \to 2^{-a}$. For $k \ge J$ and $2^m \le \omega < 2^{m+1}$ the index $\lceil \omega k \rceil$ is at least $2^m k$, so

$$\nu_{\lceil \omega k \rceil} \le \nu_{2^m k} \le 2^{-m(a - \delta)} \nu_k \le 2^{a - \delta} \omega^{-(a - \delta)} \nu_k ,$$

and once $\nu_k / \kappa \le 2$ the integrands are at most $2^{1 + a - \delta} \omega^{-(a - \delta)}$, which is integrable on $(1, \infty)$ because $a - \delta = (a + 1)/2 > 1$. By dominated convergence, as $n \to \infty$,

$$\frac{1}{k} \sum_i q_i \to \int_0^\infty \frac{\mathrm{d}\omega}{1 + \omega^a} , \qquad \frac{1}{k} \sum_i q_i (1 - q_i) \to \int_0^\infty \frac{\omega^a}{(1 + \omega^a)^2} \, \mathrm{d}\omega ,$$

both finite and positive. The derivative of $\omega / (1 + \omega^a)$ is $1/(1 + \omega^a) - a \omega^a / (1 + \omega^a)^2$, and $\omega / (1 + \omega^a)$ vanishes at zero and at infinity because $a > 1$, so the first integral is $a$ times the second. Hence $\mathcal{E}_0 \to a$.

**Index $-1$: the limit is one.** Fix an integer $M \ge 1$ and $u > 1$ with $u^Q = 2^M$ for an integer $Q$, and cut the indices $k < i \le 2^M k$ into the blocks $u^m k < i \le u^{m+1} k$, $m = 0, \dots, Q - 1$. A block holds at least $(u^{m+1} - u^m) k - 1$ indices, and since the spectrum is non-increasing, each eigenvalue in it is at least $\nu_{\lceil u^{m+1} k \rceil}$. Dividing by $k \nu_k$ and letting $k \to \infty$ block by block, with $\nu_{\lceil u^{m+1} k \rceil} / \nu_k \to u^{-(m+1)}$,

$$\liminf_{k \to \infty} \frac{T_k}{k \nu_k} \ge (u - 1) \sum_{m=0}^{Q-1} u^{m} u^{-(m+1)} = \frac{u - 1}{u} \, Q = \frac{u - 1}{u \log u} \, M \log 2 ,$$

which tends to $M \log 2$ as $u \downarrow 1$. Since $M$ is arbitrary, $T_k / (k \nu_k) \to \infty$, so $r_k / k \ge T_k / (k \nu_k) \to \infty$ and $k / r_k \to 0$. By [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]], whose hypothesis (a fixed spectrum with infinitely many non-zero eigenvalues) holds here, $\mathcal{E}_0 \to 1$.

**Rapid variation: the limit is infinite.** Fix $\beta \in (0, 1/4)$ and $u > 1$. There is $J$ with $\nu_{2j} \le \beta \nu_j$ for $j \ge J$, so for $j \ge J$, cutting the indices from $j$ on into the blocks $2^m j \le i < 2^{m+1} j$,

$$\sum_{i \ge j} \nu_i \le \sum_{m \ge 0} 2^m j \, \nu_{2^m j} \le \frac{j \nu_j}{1 - 2 \beta} .$$

For the index $j = \lceil u k \rceil \ge J$, and the indices from $k$ to $j - 1$, at most $(u - 1) k + 1$ of them, each at most $\nu_k$,

$$\frac{\sum_{i \ge k} \nu_i}{k \nu_k} \le (u - 1) + \frac{1}{k} + \frac{2 u}{1 - 2 \beta} \cdot \frac{\nu_{\lceil u k \rceil}}{\nu_k} ,$$

whose last term tends to zero by rapid variation. So $\limsup_k \sum_{i \ge k} \nu_i / (k \nu_k) \le u - 1$ for every $u > 1$, and the ratio tends to zero. Applied at the index $k + 1$, this gives $r_k = \sum_{i \ge k+1} \nu_i / \nu_{k+1} = o(k + 1)$, so $k / r_k \to \infty$, and [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]] gives $\mathcal{E}_0 \to \infty$. $\square$

## Remarks

- [[mallinar2022benign]] proves the three classes for three families (Theorem 3.1) and states the general rule as a heuristic that it leaves open; this note proves the rule for every spectrum that varies regularly or rapidly, within the omniscient risk estimate. For the exact power law $i^{-a}$ the source finds the limiting risk $a \sigma^2$; here the coefficient tends to $a$ for every spectrum that varies regularly with index $-a$, whatever its slowly varying factor, so under the [[Gaussian design ansatz]] the ridgeless fit of the zero target with label noise of variance $\sigma^2$ has the same limiting risk $a \sigma^2$. At $a = 1$ the limit is the benign case.
- The convergence can be slow. Computed on the first $4 \times 10^7$ eigenvalues, at $n = 10^5$ the coefficient is $2.002$ for $i^{-2}$, but $1.92$ for $i^{-2} \log(i + \mathrm{e})$, $2.17$ for $i^{-2} (\log(i + \mathrm{e}))^{-2}$ and $2.74$ for $i^{-3} (\log(i + \mathrm{e}))^3$, each still moving towards its index as $n$ grows from $10^2$: the slowly varying factor sets the speed, not the limit.
- Regular variation is what the staircases of [[The decay rate of a kernel spectrum does not decide how ridgeless regression overfits]] lack: on them $\nu_{\lceil u k \rceil} / \nu_k$ has no limit, because it is one inside a step and tiny across a drop. Between the two notes, the heuristic is true for spectra that decay regularly and false for spectra in general.
- The statement is proved about the omniscient risk estimate. What it says about kernel regression rests on the [[Gaussian design ansatz]], which both [[mallinar2022benign]] and [[zhou2023agnostic]] take as their starting point.
- [[mallinar2022benign]] notes that no well-known kernel in a finite dimension has a spectrum that decays slower than every power law with exponent above one; this note does not change that, and it does not give such a kernel.
