---
type: paper
title: "Adafactor: Adaptive Learning Rates with Sublinear Memory Cost"
authors: [Noam Shazeer, Mitchell Stern]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning, PMLR 80:4596-4604"
arxiv: "1804.04235"
summary: Proposes Adafactor, which estimates the second moment of the gradient from running averages of its row and column sums, so that an $n \times m$ weight matrix needs $O(n+m)$ auxiliary storage instead of $O(nm)$.
review: draft
---

## What it shows

- Proposes factored second moments for Adam in Algorithm 2, with Adam's bias correction: for a weight matrix it keeps exponential moving averages of the row sums and of the column sums of the squared gradient, reconstructs the second-moment estimate from their outer product divided by the total sum, and scales the gradient by its entrywise inverse square root. Combining this with the other proposals of the paper gives [[Adafactor]] in Section 8, which needs no bias correction. For an $n \times m$ matrix the factored estimate reduces the optimizer's memory from $O(nm)$ to $O(n+m)$ (Section 3).
- Proves (Lemma 1) that for rank one the factors that minimize the elementwise generalized Kullback-Leibler divergence are exactly those whose product is the outer product of the row sums and the column sums of the matrix, divided by its total sum, so that the projection depends only on those sums and therefore commutes with exponential smoothing.
- Reports that Adam with factored second moments matches Adam with full second moments on Transformer machine translation with a warmup: BLEU 25.4 for the factored run without update clipping against 25.6 for the full one (Table 2, (C) against (A)).
- Attributes instability in Adam without a warmup to an out-of-date second-moment estimator, measured by a root-mean-square of the unscaled update far from one, and proposes update clipping at a threshold $\kappa$, which raises BLEU without warmup from 0.2 to 22.4 (Table 2, (C) against (J)); the source writes `d` for the threshold.
- Proposes the decay schedule $\hat\beta_t = 1 - t^{-c}$ with $c > 0$, which starts at zero and needs no bias correction; the condition that past gradients lose their weight holds only for $c \le 1$ (Section 7.2). Algorithm 6 proposes $c = 0.8$, which the factored runs with relative step sizes in Table 2, (O) and (P), use; row (N) uses the same schedule with an absolute step size, and Section 7.3 reports runs with $c = 0.5$ and $c = 1.0$ (rows (K) and (M)).
- Proposes relative step sizes, which multiply the root-mean-square of the parameters, lower-bounded by a small constant, and reports that they are more resilient to differently scaled embedding parameters (Table 3).

> [!notation]
> - $\hat\beta_t$ — the decay rate of the second-moment accumulator at step $t$; the source writes `\hat{\beta_2}_t`.
> - $c$ — the exponent of the proposed decay schedule.
> - $\kappa$ — the threshold of update clipping; the source writes `d`.
> - $\operatorname{RMS}$ — the root-mean-square of the entries of a vector or matrix.

## Limits

The paper's evidence is empirical, from Transformer machine translation on WMT 2014 English-to-German; it proves no convergence statement for Adafactor and no bound on how far the factored second-moment estimate is from the full one. The attribution of the instability without a warmup to out-of-date second moments is a hypothesis, which the paper supports by curing the instability with clipping and says it does not prove (Section 5). Lemma 1 is a statement about the rank-one projection of a fixed nonnegative matrix, not about the training dynamics of the estimate. The comparison numbers come from shorter training runs than those of the Transformer paper and are not comparable with its scores, as Section 9.1 says.
