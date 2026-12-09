---
type: result
summary: "With small augmentation, an over-parametrized two-layer linear network trained on the InfoNCE loss has a low-rank embedding covariance, a dimensional collapse by implicit regularization."
rigor: proved
kind: corollary
provenance: published
source: "[[jing2022dimensional]]"
locator: "Corollary 2"
assumes: ["[[Two-layer linear contrastive embedding model]]", "[[InfoNCE loss]]", "[[Gradient flow (definition)]]", "[[Small augmentation in the two-layer contrastive model]]"]
uses: ["[[Embedding covariance]]", "[[Weight matrices of a two-layer linear contrastive model align]]", "[[Singular values of a two-layer linear contrastive model evolve at rates proportional to themselves]]"]
shows: ["[[Dimensional collapse]]"]
explains: ["[[Dimensional collapse]]"]
about: ["[[Contrastive learning theory]]"]
review: draft
---

With [[Small augmentation in the two-layer contrastive model|small augmentation]] and an over-parametrized linear network, the [[Embedding covariance|embedding covariance]] of the [[Two-layer linear contrastive embedding model|two-layer linear contrastive model]] becomes low rank: the embedding space is dimensionally collapsed, with no strong augmentation to blame.

```quote
Corollary 2 (Dimensional Collapse Caused by Implicit Regularization) . With small augmentation and over-parametrized linear networks, the embedding space covariance matrix becomes low-rank.
```

## Remarks

- The source derives it from [[Weight matrices of a two-layer linear contrastive model align|Theorem 2]] and [[Singular values of a two-layer linear contrastive model evolve at rates proportional to themselves|Theorem 3]]: as $W^{(2)} W^{(1)}$ evolves to be low rank, so is the embedding covariance $C$.
- The collapse is an implicit regularization: nothing in the [[InfoNCE loss]] or in the training asks for a low-rank embedding; the low-rank solution is what the dynamics of the over-parametrized product reaches.
- The source verifies it in a toy experiment of $16 \times 16$ weight matrices (Figure 6(c)) and reports empirically that more layers and a nonlinearity amplify the effect (Appendix C).