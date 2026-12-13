---
type: paper
title: "Why and When Does Random Reshuffling Beat SGD?"
authors: [Xingtu Liu]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.12053"
summary: On a quadratic finite sum, the pairings among the samples give one epoch of random reshuffling a contraction, and its expected update operator has norm at most that of SGD with replacement up to a step size of order $n^{-1/2}$.
review: draft
---

> [!notation]
> - $M_i$ — the curvature matrix of the $i$-th component of the quadratic finite sum, with $0 \preceq M_i \preceq I$.
> - $A_i$, $\alpha$ — the update matrix of one step on the $i$-th component, $A_i = I - \alpha M_i$, and the step size $\alpha$ that multiplies it.
> - $F$ — the expected update operator of one epoch of reshuffling, over the random order of the samples.
> - $G$ — the expected update operator of one step of SGD with replacement, so that $G^n$ is that of $n$ such steps.
> - $C$ — the part of $F$ that the paper's decomposition separates out: the cycles of length three or more among the samples, the rest being the pairings.
> - $\xi_i$, $Z_\xi$ — independent standard normal draws, one per sample, and the matrix $\sum_i \xi_i X_i$ that they perturb; $X_i$ is the update matrix written as $I$ plus a small part.

## What it shows

- The expected update operator of one epoch of reshuffling, $F$, is written as a sum over the cycles of the permutation that orders the samples and separated into a pairing part $H$ and a remainder $C$ with the cycles of length three or more (Proposition 2.3). The pairing part is the expectation of a Gaussian-perturbed matrix exponential, $H = \mathbb{E}_\xi[\exp(S + \mathrm{i} Z_\xi)]$, and its norm is therefore at most one whatever the step size and whether the matrices commute (Proposition 2.5).
- For update matrices $A_i = I - \alpha M_i$ with $(1-\alpha) I \preceq A_i \preceq I$, the spectral norm of the reshuffling epoch is at most that of $n$ steps of SGD with replacement, $\lVert F \rVert \le \lVert G^n \rVert$, whenever $0 \le \alpha \le 1/(16\sqrt{n} + 1)$ (Theorem 3.4). Both operators being symmetric, the same holds after any number $K$ of epochs, so the sufficient step size does not shrink with the number of epochs.
- The order $n^{-1/2}$ cannot be improved: for every sufficiently large $n$ there are symmetric $n \times n$ matrices $0 \preceq M_i \preceq I$ and a step size $\alpha_n^{\mathrm{fail}} \sim 2\pi/\sqrt{n}$ at which $\lVert F^K \rVert > \lVert G^{nK} \rVert$ for every $K \ge 1$, with matrices whose condition numbers converge to one as $n$ increases (Theorem 3.5). The supremum of the step sizes for which the one-epoch inequality holds for every such collection is then of order $n^{-1/2}$.
- Theorem 3.4 improves the sufficient step-size scale of Peng (2026) from $n^{-2}$ to $n^{-1/2}$; together Theorems 3.4 and 3.5 establish the optimal order of the step-size threshold for the RS–GD inequality of the COLT 2021 open problem of Yun, Sra and Jadbabaie (2021), and in combination with the refutation of the SS-RS inequality in Peng (2026) sharpen the resolution of the original conjecture.
- On a smooth, strongly convex quadratic finite sum built from the simplex construction of the earlier counterexample, with the step size $0.9\, n^{-p}$ for $p$ in $[0.2, 1]$ and $n$ from $10^2$ to $10^6$, the expected loss of reshuffling is below that of SGD with replacement for small enough step sizes, and the crossover approaches $p = 1/2$ as $n$ grows. The paper says that this experiment compares the two methods in terms of their expected losses and is not a direct verification of the two theorems, which compare the operators; Appendix B says that the experiment measures expected loss on a prescribed family of instances, whereas Theorem 3.5 concerns a worst-case comparison.

## Limits

- Every theorem is about the expected update operator of a quadratic finite-sum objective whose components satisfy $0 \preceq M_i \preceq I$; the paper's Section 1 also gives a second-order expansion for general smooth objectives (eq. 1.7), but no theorem about them.
- The comparison is between the spectral norms of the expected operators after the same number of component-gradient evaluations, and not between the losses of the two runs; the paper says that the experiment compares the two methods in terms of their expected losses and is not a direct verification of the two theorems, which compare the operators, and Appendix B says that the experiment measures expected loss on a prescribed family of instances, whereas Theorem 3.5 concerns a worst-case comparison.
- The theorems are worst-case over every collection $0 \preceq M_i \preceq I$. The constants $1/16$ and $1/255$ are those of the proof, and the counterexample is built in dimension $n$ along one direction.
