---
type: paper
title: "The Surprising Agreement Between Convex Optimization Theory and Learning-Rate Scheduling for Large Model Training"
authors: [Fabian Schaipp, Alexander Hägele, Adrien Taylor, Umut Şimşekli, Francis Bach]
year: 2025
venue: "arXiv preprint"
arxiv: "2501.18965"
doi:
summary: Shows that a suboptimality bound from non-smooth convex optimization reproduces the loss curves of cosine and warmup-stable-decay schedules, and that under the bound cooldown removes a logarithmic term.
review: draft
---

> [!notation]
> - $D$ — the distance from the initial point to the point of interest $x_\star$.
> - $\gamma$ — the base learning rate: the multiplicative constant of the schedule.
> - $T$ — the training horizon, in steps; $T_0$ the step at which the cooldown begins.
> - $G$ — the bound on the gradient norms, $G_t = G$ for all $t$.
> - $g_t$ — the stochastic subgradient at step $t$.

## What it shows

- **Theorem 3.1** (following Defazio et al. 2023, Thm. 10): for subgradient methods on a convex Lipschitz objective, the expected suboptimality is bounded by $[D^2 + \gamma^2 \sum \eta_t^2 \mathbb{E}\lVert g_t \rVert^2]/(2\gamma\bar{\eta}_T)$ plus a second term; minimising the bound over the base learning rate $\gamma$ (Corollary 3.3) gives a bound $\Omega_T$ that depends on the whole schedule shape.
- Plugging in the schedules: the **constant schedule** gives the bound $DG\sqrt{(1 + H_{T-1})/T}$ with its harmonic logarithm, while the **wsd schedule** with cooldown length $T_0$ a fixed fraction of $T$ gives a bound whose square root contains no logarithmic term in $T$ (Theorem 3.4): the improvement of wsd over the constant schedule is essentially the absence of the logarithmic term, and it happens during the cooldown period.
- The shape of the bound $\Omega_t$ matches the empirical validation loss of a 210M Llama-type model trained with [[AdamW]], for both wsd and cosine and at several training lengths, including the sudden drop of the wsd loss during cooldown (Section 2, Figure 1).
- Simulations of the bound (Section 4): with the base learning-rate fully tuned, the optimal cooldown fraction is 1, i.e. linear decay from the start; for a fixed base rate the optimal cooldown fraction can be smaller than one, a parabola shape that also appears in the real experiments (Figure 5, Figure 21). The sudden drop appears in the bound only when the gradient norms do not go to zero (Section 4.2, Figure 6), and it also appears in PEP lower bounds and for SGD on a two-dimensional non-smooth convex problem, so it is not specific to the architecture or to non-convexity (Section 4.3).
- The theory transfers: for continued training of 124M and 210M Llama-type models, extending the schedule with the theoretically optimal learning-rate improves performance, and the optimal learning-rate transfers across schedules (Section 5, Figures 10 and 12).

## Limits

- The bounds are for subgradient methods on convex Lipschitz objectives (assumptions (A1), (A3)); the match with language-model training is empirical, presented as a surprising agreement rather than a derivation from the training setup.
- Theorem 3.4 suppresses terms for space; the full version is Theorem G.1, and the schedule it bounds has no warmup.
- The bound involves the distance $D$ to the point of interest and the gradient-norm bounds $G_t$, which are not measured in the training runs; the applications tune the base rate rather than verify the constants.
- The paper is an arXiv preprint (v2, 2025-07-24); the arXiv record carries no venue and no DOI.