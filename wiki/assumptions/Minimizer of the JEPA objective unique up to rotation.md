---
type: assumption
summary: The population JEPA objective has a single orbit of global minimizers under rotation of the embedding, so any two minimizers differ by one orthogonal transformation.
axis: objective
source: "[[balestriero2026proving]]"
locator: "Section 1, Contribution 1 and Section 2.1"
review: draft
---

The global minimizers of the population JEPA objective form one orbit under rotations of the embedding: any two minimizers differ by a single orthogonal transformation. For the whitened JEPAs of the source this uniqueness holds under a spectral gap of the normalized adjacency matrix of the positive-pair graph, between the top embedding-dimension eigenvalues and the next one.

```quote
In an idealized model, any number of JEPAs trained separately on renderings of one world learn the same embedding up to one rotation each when their positive pairs relate the same world states and their minimizers are unique up to rotation, as we prove for whitened JEPAs under a spectral gap (Sections 2.1 and 2.1); otherwise, their misalignment is bounded by the mismatch of their positive pairs (Section 2.2).
```

## Remarks

- The source writes that the key assumption is uniqueness up to rotation, which holds for JEPAs with second-order anti-collapse under a spectral gap ([[balestriero2026proving]], Section 2.1).
- In the proof, Ky Fan's maximum principle identifies the minimizers with orthogonal images of the top $k$ eigenvectors of the positive-pair graph when the top $k$ eigenvalues are strictly separated from the rest ([[balestriero2026proving]], Appendix A.2).
