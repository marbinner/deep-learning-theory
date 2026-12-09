---
type: result
kind: corollary
summary: With strong augmentation the embedding covariance of the linear contrastive model becomes low rank, so the embedding space is dimensionally collapsed.
rigor: proved
provenance: published
source: "[[jing2022dimensional]]"
locator: "Corollary 1"
assumes: ["[[Linear contrastive embedding model]]", "[[InfoNCE loss]]", "[[Gradient flow (definition)]]", "[[Strong augmentation in the linear contrastive model]]"]
shows: ["[[Dimensional collapse]]"]
uses: ["[[Embedding covariance]]", "[[Strong augmentation makes the linear contrastive weight matrix singular]]"]
explains: ["[[Dimensional collapse]]"]
about: ["[[Contrastive learning theory]]"]
review: draft
---

With [[Strong augmentation in the linear contrastive model|strong augmentation]], the [[Embedding covariance|embedding covariance]] $C$ of the [[Linear contrastive embedding model|linear contrastive model]] becomes low rank: the embedding space is dimensionally collapsed.

```quote
Corollary 1 (Dimensional Collapse Caused by Strong Augmentation) . With strong augmentation, the embedding space covariance matrix becomes low-rank.
```

## Remarks

- The source derives it from [[Strong augmentation makes the linear contrastive weight matrix singular|Theorem 1]]: $C = \frac{1}{n} W^{(1)} \bigl(\sum_i (x_i - \bar{x})(x_i - \bar{x})^\top\bigr) W^{(1)\top}$, and a $W^{(1)}$ with vanishing singular values makes $C$ low rank.
- The source verifies it by simulation on isotropic Gaussian inputs with additive Gaussian augmentation of amplitude $k$: the weight spectrum shows vanishing singular values for large $k$ (Figure 3).
- The theorem and its corollary are about a linear model; the extension to nonlinear networks is empirical in the source (Section 4.2 and Appendix C).