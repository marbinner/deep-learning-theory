---
type: assumption
summary: The JEPA objective is the identity-predictor prediction term plus a second-order anti-collapse term, both invariant to a common rotation of the embeddings.
axis: objective
source: "[[balestriero2026proving]]"
locator: "Section 2.1"
review: draft
---

The objective of a [[Joint-embedding predictive architecture (definition)|joint-embedding predictive architecture]] is a prediction term between the two embeddings of a positive pair plus a second-order anti-collapse term that depends only on the distribution of the embeddings. The predictor is the identity, and both terms are invariant to a common rotation of the embeddings: applying the same orthogonal transformation to both embeddings leaves the value of the objective unchanged. The second-order anti-collapse term is the whitening constraint studied by the source, which centers the embedding coordinates and makes their covariance under the world distribution the identity.

```quote
As in our experiments, the predictor is the identity: $\ell$ compares the two embeddings directly, whereas JEPAs used as world models predict one embedding from the other through a learned predictor, often conditioned on an action, which our analysis does not cover. Both $\ell$ and $\Omega$ are invariant to rotations $\boldsymbol{Q}\in\mathrm{O}(k)$: $\ell(\boldsymbol{Q}a,\boldsymbol{Q}b)=\ell(a,b)$, and rotating every embedding leaves $\Omega$ unchanged. [...] In words, a JEPA with second-order anti-collapse learns the top eigenvectors of the graph its positives draw, the population form of Laplacian eigenmaps [8, 4, 19], unique up to rotation when the spectrum has a gap.
```

## Remarks

- The source's formal argument restricts the embeddings to be centered and whitened over the world distribution, so that the coordinate functions have zero mean and identity covariance under it, before applying Ky Fan's maximum principle to characterize the minimizers ([[balestriero2026proving]], Appendix A.2).
- The source notes that spectral contrastive learning and whitened MSE fit this objective form, and that VICReg and Barlow Twins do so in a whitened hard-constraint limit ([[balestriero2026proving]], Sections 2.1 and A.1).
