---
type: paper
title: "Is Deeper Better only when Shallow is Good?"
authors: [Eran Malach, Shai Shalev-Shwartz]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1903.03488"
summary: Gives a depth separation for fractal distributions and proves that when the distribution is concentrated on the fine details, gradient-based training of a deep network fails, so depth separation does not by itself imply learnability.
review: draft
---

## What it shows

- Cantor distributions with a coarse-to-fine structure are realizable by deep ReLU networks of depth linear in the fractal depth and width linear in the input dimension and the number of branches, while a one-hidden-layer network needs width exponential in that depth to realize them (Section 4.1, Theorem 1, Theorem 2 and Corollary 2).
- For a fine Cantor distribution, the population gradient of a randomly initialized deep network is exponentially small and its error is close to $1/2$ with high probability; the bound is stated in terms of the approximation curve of the distribution (Theorem 5).
- Consequently there is a distribution on $\mathbb{R}\times\{\pm 1\}$ that a depth-$t$ width-$10$ network realizes, that a one-hidden-layer network needs at least $2^{t-1}$ units to realize, and on which any gradient-based algorithm of the stated form returns error $1/2$ with probability at least $1-\delta$ (Corollary 4).
- The paper conjectures that the property holds generally: a distribution that no shallow network approximates is not learnable by gradient descent even with a deep architecture (Conjecture 1).

> [!notation]
> - $\delta$ — the failure probability of the statement.

## Limits

- The distributions are synthetic Cantor sets, and the theorem fixes the initialization (uniform weights of scale $1/(2n_{\mathrm{in}})$, bias $1/2$) and the hinge loss; the statement is about gradient-based algorithms in that setting, not about every training procedure.
- The result is an existence statement for each width $k\ge 10$ and depth $t$ above a logarithmic threshold; it does not identify which real data distributions have the property.
- The experiments in Section 6 are on the same synthetic fractal distributions, so they illustrate the theory rather than test it on natural data.
