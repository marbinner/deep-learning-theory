---
type: result
summary: Across 200 fits in ten cells of the nested-feature sparse autoencoder experiment, no fit fully recovers the true dictionary or merges two features, and the fits instead enter a diffuse phase.
rigor: empirical
provenance: published
source: "[[plascencia2026diffuse]]"
locator: "Section 5, Table 1 and The diffuse phase"
assumes: ["[[Nested random features in a sparse autoencoder]]", "[[Gaussian decoder initialization in the nested-feature experiment]]", "[[Full-batch Adam with decoder renormalization]]", "[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Sparse autoencoders are trained with a sparsity penalty]]"]
about: ["[[Sparse autoencoders]]"]
review: draft
---

In the nested-feature experiment with [[Nested random features in a sparse autoencoder|256 random true features in 64 dimensions and a fraction of nested parent-child pairs]], the source fits 20 independently initialized [[Sparse autoencoder (definition)|sparse autoencoders]] in each of ten $(\gamma,\lambda,M)$ cells, for 200 fits total, using [[Full-batch Adam with decoder renormalization|full-batch Adam with renormalized decoder columns]]. Under the predefined criteria, none of the 200 fits fully recovers all 256 true features, and none contains a live atom that satisfies the pairwise merge criterion. Instead, the fits enter a diffuse phase: reconstruction error is near its floor, the matched-feature fraction is at most 0.036, the median best cosine is between 0.472 and 0.727, and the learned codes are 9.9 to 27.9 times denser than the ground-truth codes. Splitting occurred only at $M=512$, in 5 of 20 runs.

```quote
Under the preregistered definitions, none of the 200 fits fully recovers all 256 features, and none contains a live atom satisfying the pairwise merge criterion.
```

## Method

The generator is [[Nested random features in a sparse autoencoder]]: $d=64$ ambient dimensions, $m=256$ true unit features, and a nesting fraction $\gamma \in [0,1]$ that makes a fraction of the 128 parent–child pairs nested. The sparse autoencoder has a centered ReLU encoder and a unit-norm linear decoder with no output bias, trained with the $\ell_1$ penalty $\lambda$ on the objective $G_\lambda$ of [[Full-batch Adam with decoder renormalization]], by full-batch Adam for $2\times 10^5$ updates on $2^{18}$ fixed training samples, with 20 initializations per cell.

Recovery requires an injection matching all 256 true features to learned atoms with cosine similarity at least 0.95. A merge is a live atom $u$ for which there exist two distinct true features $i\neq k$ and coefficients $\alpha,\beta\ge 0.1$ with $\lVert u-\alpha v_i-\beta v_k\rVert_2\le 0.05$, while $\langle u,v_i\rangle\le 0.9$ and $\langle u,v_k\rangle\le 0.9$. A feature is split if at least two live atoms have cosine similarity at least 0.95 with it; an atom is live if it activates above $10^{-8}$ on at least one evaluation sample.

> [!notation]
> - $u$ — a live learned decoder atom.
> - $v$ — a true unit feature direction; $v_i$ and $v_k$ are the directions of the two distinct true features $i$ and $k$.
> - $\alpha$, $\beta$ — nonnegative coefficients of the two true feature directions.

## Remarks

The source calls the observed combination of near-floor reconstruction error, matched-feature fraction below 0.04, and code density about an order of magnitude above the ground truth the diffuse phase. It reports that the same zero-recovery and zero-merge outcome over 3,300 additional minibatch-Adam fits across the full 165-cell grid, with occasional splits in 34 cells at $M=512$ and at most 30% of runs. The paper cautions that the trained amortized sparse autoencoders are not minimizers of the exact-coding two-feature theory, so the absence of merges does not show that optimization missed a global minimum. Individual features do match in 44 of the 200 runs (215 matched assignments, 0.42% of possible assignments), and the source does not test dictionary sizes beyond $M=256$ and $M=512$ in the canonical grid.
