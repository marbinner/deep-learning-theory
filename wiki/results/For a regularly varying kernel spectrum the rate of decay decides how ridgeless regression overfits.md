---
type: result
summary: "For a kernel spectrum that varies regularly or rapidly, ridgeless overfitting is benign at index minus one, tempered at an index below minus one, and catastrophic under rapid decay, as the heuristic of Mallinar et al. says."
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

- if the spectrum varies regularly with index $-1$, overfitting is benign: $\mathcal{E}_0 \to 1$;
- if it varies regularly with index $-a$ for some $a > 1$, overfitting is tempered: $\mathcal{E}_0$ has a limit in $(1, \infty)$;
- if it varies rapidly, overfitting is catastrophic: $\mathcal{E}_0 \to \infty$.

The three classes are those of the heuristic in [[A spectrum that decays slower than every power law fits benignly]], for spectra that decay in a regular way. Spectra that from some index on equal $i^{-1} (\log i)^{-b}$ with $b > 1$, a power law $i^{-a}$ with $a > 1$, and $i^{-\log i}$ or $\mathrm{e}^{-i}$ are examples of the three. For spectra that are not regular the heuristic fails, as [[The decay rate of a kernel spectrum does not decide how ridgeless regression overfits]] shows.

> [!notation]
> - $u$ — in the definitions and the proof, the factor by which an index is multiplied.
> - $M$ — in the proof, the number of doublings of the index that the head of the tail spans.
> - $J$ — in the proof, an index beyond which a ratio of eigenvalues is within the bound that the proof fixes.
> - $\delta$ — in the proof, a margin below $a - 1$.
> - $\beta$ — in the proof, a small positive number.
> - $Q$ — in the proof, the number of blocks into which the head of the tail is cut; $u^Q = 2^M$.

## Proof

By [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]], whose hypothesis (a fixed spectrum with infinitely many non-zero eigenvalues) holds here, it suffices to show that $k / r_k$ tends to $0$, to $a - 1$ and to $\infty$ in the three cases, where $r_k = T_k / \nu_{k+1}$ is the first effective rank of [[Effective rank of a covariance]] and $T_k = \sum_{i > k} \nu_i$. Write $\theta_k = T_k / (k \nu_k)$.

**Neighbouring eigenvalues.** Under regular variation, for every $u > 1$ and all large $k$ the index $k + 1$ is at most $\lceil u k \rceil$, so $1 \ge \nu_{k+1} / \nu_k \ge \nu_{\lceil u k \rceil} / \nu_k \to u^{-a}$. Letting $u \downarrow 1$, $\nu_{k+1} / \nu_k \to 1$, and therefore $r_k / k$ and $\theta_k$ have the same limit.

**The head of the tail.** Fix an integer $M \ge 1$ and $u > 1$ with $u^Q = 2^M$ for an integer $Q$, and cut the indices $k < i \le 2^M k$ into the blocks $u^m k < i \le u^{m+1} k$, $m = 0, \dots, Q - 1$. A block holds between $(u^{m+1} - u^m) k - 1$ and $(u^{m+1} - u^m) k + 1$ indices, and since the spectrum is non-increasing, each eigenvalue in it lies between $\nu_{\lceil u^{m+1} k \rceil}$ and $\nu_{\lceil u^m k \rceil}$. Under regular variation with index $-a$, dividing by $k \nu_k$ and letting $k \to \infty$ block by block,

$$(u - 1) \sum_{m=0}^{Q-1} u^{m} u^{-a(m+1)} \le \liminf_{k \to \infty} \frac{\sum_{k < i \le 2^M k} \nu_i}{k \nu_k} \le \limsup_{k \to \infty} \frac{\sum_{k < i \le 2^M k} \nu_i}{k \nu_k} \le (u - 1) \sum_{m=0}^{Q-1} u^{m} u^{-a m} .$$

The two sides are a lower and an upper Riemann sum of $\int_1^{2^M} x^{-a} \, \mathrm{d}x$ on the points $u^m$, and as $u \downarrow 1$ with $M$ fixed both tend to that integral.

**Index $-1$: benign.** The integral is $M \log 2$, so $\liminf_k \theta_k \ge M \log 2$ for every $M$. Hence $\theta_k \to \infty$, $r_k / k \to \infty$ and $k / r_k \to 0$.

**Index $-a$ with $a > 1$: tempered.** Let $\delta = (a - 1)/2$. Since $\nu_{2j} / \nu_j \to 2^{-a}$, there is $J$ with $\nu_{2j} \le 2^{-(a - \delta)} \nu_j$ for all $j \ge J$, and so $\nu_{2^m k} \le 2^{-m(a - \delta)} \nu_k$ for $k \ge J$ and every $m$. The rest of the tail is then small uniformly in $k \ge J$:

$$\sum_{i > 2^M k} \nu_i \le \sum_{m \ge M} 2^m k \, \nu_{2^m k} \le k \nu_k \sum_{m \ge M} 2^{-m(a - 1 - \delta)} = k \nu_k \frac{2^{-M\delta}}{1 - 2^{-\delta}} .$$

Together with the head, $\theta_k$ has its lower and upper limits within $2^{-M\delta} / (1 - 2^{-\delta})$ of $\int_1^{2^M} x^{-a} \, \mathrm{d}x = (1 - 2^{-M(a-1)}) / (a - 1)$ for every $M$. Letting $M \to \infty$, $\theta_k \to 1 / (a - 1)$, so $r_k / k \to 1/(a - 1)$ and $k / r_k \to a - 1 \in (0, \infty)$.

**Rapid variation: catastrophic.** Fix $\beta \in (0, 1/4)$ and $u > 1$. There is $J$ with $\nu_{2j} \le \beta \nu_j$ for $j \ge J$, so for $j \ge J$, cutting the indices from $j$ on into the blocks $2^m j \le i < 2^{m+1} j$,

$$\sum_{i \ge j} \nu_i \le \sum_{m \ge 0} 2^m j \, \nu_{2^m j} \le \frac{j \nu_j}{1 - 2 \beta} .$$

For the index $j = \lceil u k \rceil \ge J$, and the indices from $k$ to $j - 1$, at most $(u - 1) k + 1$ of them, each at most $\nu_k$,

$$\frac{\sum_{i \ge k} \nu_i}{k \nu_k} \le (u - 1) + \frac{1}{k} + \frac{2 u}{1 - 2 \beta} \cdot \frac{\nu_{\lceil u k \rceil}}{\nu_k} ,$$

whose last term tends to zero by rapid variation. So $\limsup_k \sum_{i \ge k} \nu_i / (k \nu_k) \le u - 1$ for every $u > 1$, and the ratio tends to zero. Applied at the index $k + 1$, this gives $r_k = \sum_{i \ge k+1} \nu_i / \nu_{k+1} = o(k + 1)$, and $k / r_k \to \infty$. $\square$

## Remarks

- [[mallinar2022benign]] proves the three classes for three families (Theorem 3.1) and states the general rule as a heuristic it leaves open; this note proves the rule for every spectrum that varies regularly or rapidly, within the omniscient risk estimate. The tempered limit here comes from [[Benign, tempered and catastrophic overfitting are separated by the effective ranks]], which gives its existence and not its value; for the exact power law $i^{-a}$, [[A power-law kernel spectrum is tempered with a fixed excess]] gives the value: the risk tends to $a \sigma^2$, so $\mathcal{E}_0 \to a$. Whether the limit is $a$ for every spectrum that varies regularly with index $-a$ is not settled here.
- Regular variation is what the staircases of [[The decay rate of a kernel spectrum does not decide how ridgeless regression overfits]] lack: on them $\nu_{\lceil u k \rceil} / \nu_k$ has no limit, because it is one inside a step and tiny across a drop. Between the two notes, the heuristic is true for spectra that decay regularly and false for spectra in general.
- The statement is proved about the omniscient risk estimate. What it says about kernel regression rests on the [[Gaussian design ansatz]], which both [[mallinar2022benign]] and [[zhou2023agnostic]] take as their starting point.
- [[mallinar2022benign]] notes that no well-known kernel in a finite dimension has a spectrum that decays slower than every power law with exponent above one; this note does not change that, and it does not give such a kernel.
