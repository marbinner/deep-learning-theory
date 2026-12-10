---
type: result
summary: The optimal representation of the Barlow Twins loss recovers kernel canonical correlation analysis, and its rank is the smallest of the representation dimension, the input dimension and the rank of the relation matrix.
rigor: heuristic
provenance: published
source: "[[balestriero2022]]"
locator: "Theorem 6"
assumes: ["[[Barlow Twins loss]]", "[[Relation matrix]]", "[[Deep network featurizer]]", "[[Exact minimizer of the training objective]]"]
independent-of: ["target", "initialization", "regime"]
about: ["[[Non-contrastive self-supervised learning]]"]
review: draft
---

Let a dataset have relation matrix $G$, and let a deep network map its examples to a representation $Z \in \mathbb{R}^{n \times m}$, the two branches' embeddings being the two views of the examples. A global minimizer of the [[Barlow Twins loss]] recovers kernel canonical correlation analysis, and the representation it produces has rank

$$\operatorname{rank}(Z) = \min\bigl(m,\, d,\, \operatorname{rank}(G)\bigr),$$

the smallest of the representation dimension, the input dimension and the rank of the relation matrix.

```quote
BarlowTwins recovers Kernel Canonical Correlation Analysis with a DN as the featurizer $\phi$ and produce a representation with rank $\min(K,D,\rank({\bm{G}}))$. (Proof in Section A.13.).
```

## Derivation

The source states the result as Theorem 6 and points to Appendix A.13 for its proof. Appendix A.13 uses the link between Barlow Twins and canonical correlation analysis derived in Section A.16 to conclude that Barlow Twins with a nonlinear deep network recovers kernel CCA, and recalls that the CCA is the regularized one that adds a constant to the denominator of the cosine similarity; it stops there. It does not derive the rank of the representation, and no other appendix does either. The rank claim is therefore stated without a proof in the source, and this note reports it as the source states it (Section 5.1 and Theorem 6 of the source).

## Remarks

- The source writes the representation dimension as `K`, the input dimension as `D`, the relation matrix as `{\bm{G}}` and the featurizer as `\phi`; this wiki writes $m$, $d$, $G$ and names the deep network in words.
- The source states the result for a deep network as the featurizer. It is a statement about the global optimum of the loss on a fixed dataset, not about a representation reached by gradient descent; the source reports that training by gradient descent drives the rank of the representation down to that of the relation matrix (Figure 9 of the source), which is evidence about the optimisation and not a proof of it.
- The rank is capped by that of the relation matrix, so if the relation matrix has low rank the optimal representation is low rank as well, even though no feature is constant: this is [[Dimensional collapse]] in the sense of the wiki, not [[Representational collapse]].
- The result is a statement about the global optimum of a loss on a fixed dataset. [[Removing the stop-gradient collapses the linear self-supervised model]] and [[Removing the predictor collapses the linear self-supervised model]] are statements about the gradient flow of the linear model, not about an optimum.
