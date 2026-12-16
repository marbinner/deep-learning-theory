---
type: result
summary: For two latents with cross-latent leakage, per-sample L1 and TopK objectives strictly favor feature splitting and absorption over the ideal orthogonal decomposition at equal reconstruction fidelity.
rigor: proved
kind: lemma
provenance: published
source: "[[jin2026crosssample]]"
locator: "Section 4.1, Lemma 4.1"
assumes: ["[[Cross-latent feature leakage]]", "[[Sparse autoencoder (definition)]]", "[[The sparse autoencoder reconstructs its input activation]]", "[[Sparse autoencoders are trained with a sparsity penalty]]"]
shows: ["[[Feature splitting]]", "[[Feature absorption]]"]
independent-of: [data, initialization, algorithm, regime]
review: draft
---

Consider the [[Cross-latent feature leakage]] model of two latent directions with leakage parameter $\alpha \in [0,1]$, under [[Sparse autoencoder (definition)|a sparse autoencoder]] trained with a per-sample sparsity objective and [[The sparse autoencoder reconstructs its input activation|reconstruction fidelity]] held equal. Then per-sample sparsity objectives, specifically $\ell_1$ regularization and TopK, strictly favor [[Feature splitting]] and [[Feature absorption]] at $\alpha \to 1$ over the ideal orthogonal decomposition at $\alpha=0$.

```quote
Per-sample sparsity constraints, specifically $\ell_{1}$ regularization and TopK, strictly favor feature splitting and absorption ($\alpha\to 1$) over the ideal orthogonal decomposition ($\alpha=0$) given equivalent reconstruction fidelity.
```

## Proof

The source proves the lemma in Section 4.1. For the $\ell_1$ penalty, it compares the total $\ell_1$ norm of the ideal orthogonal code and the leaked code on the overlap samples, where the leaked code distributes one feature's activation across two latents; Minkowski's inequality gives a strict decrease of the total $\ell_1$ norm for every $\alpha>0$. For TopK, on the overlap samples the ideal decomposition requires two active latents (the feature and the residual) while a full split or absorption with $\alpha=1$ represents the same vector with one active latent, saving one entry of the sparsity budget.

## Remarks

The lemma is about a local two-latent activation pattern at equal reconstruction fidelity, not about the global minimizer of a full sparse autoencoder objective or about what optimization converges to. Its proof uses the source's Table 2 activation pattern, in which samples in one block have only the feature component and samples in the other block carry both the feature and the orthogonal residual. The paper also proposes a cross-sample consistency regularizer to mitigate splitting and absorption and reports experiments on that regularizer; those empirical results are not part of this lemma.
