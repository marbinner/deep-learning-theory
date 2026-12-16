---
type: assumption
summary: In the terminal phase of training, within-class features have nearly vanished, the centred class means nearly form a simplex tight frame, and the classifier nearly aligns with them.
axis: trajectory
source: "[[liu2026glitching]]"
locator: "Section 3.1, Definition 3.3; Section 3.2, Theorem 3.4"
uses: ["[[The four properties of neural collapse]]"]
review: draft
---

In the terminal phase of training, for each class the feature vectors of its training examples are close to their class mean (NC1), the centred class means are close to the vertices of a simplex equiangular tight frame (NC2), and the classifier rows are close to the centred class means (NC3). The source assumes the model has reached an approximate state of this kind before analysing the drift of the classifier and feature means.

```quote
The Neural Collapse state is defined by the following conditions:
NC1: Variability Collapse. Intra-class feature variability vanishes. For any sample $i$ of class $k$, the feature vector $\bm{h}_{k,i}$ converges to the class mean $\bm{\mu}_{k}$;
NC2: Simplex ETF. The centered class means $\bm{\mu}_{k}^{*}=\bm{\mu}_{k}-\bm{\mu}_{G}$ (where $\bm{\mu}_{G}$ is the global mean) form a Simplex Equiangular Tight Frame (ETF);
NC3: Self-Duality. The classifier weight row vectors $\bm{W}_{k}$ align with the centered class means $\bm{\mu}_{k}^{*}$.
```

## Remarks

- [[The four properties of neural collapse]] defines the limiting state studied by [[papyan2020prevalence]], including its nearest-class-centre decision rule; this condition keeps the three geometric properties that the source's proof uses.
- The source assumes an approximate NC state in Theorem 3.4, and in Theorem 3.7 assumes the geometric conditions of Proposition 3.6 (NC1, NC2, NC3′ and the global weight mean orthogonal to the subspace spanned by the centred classifier rows). It does not prove that training reaches it.
