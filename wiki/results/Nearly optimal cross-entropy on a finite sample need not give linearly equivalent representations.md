---
type: result
summary: "In the canonical discriminative model family with at least M+1 labels, two models can fit a single-label-per-input dataset with arbitrarily small cross-entropy loss while their representations are far from linearly equivalent."
rigor: proved
kind: corollary
provenance: published
source: "[[nielsen2025closeness]]"
locator: "Section 3, Corollary 3.2"
assumes: ["[[Canonical discriminative model family]]", "[[Cross-entropy loss]]", "[[Every input in the sample has one label]]"]
independent-of: [architecture, initialization, algorithm, regime]
about: ["[[Identifiability at finite sample size]]"]
review: draft
---

Consider the [[Canonical discriminative model family]] with representation dimension $M \ge 2$ and a finite label set of size $k \ge M+1$, trained with the [[Cross-entropy loss]] on a dataset in which [[Every input in the sample has one label|every input carries only one label]]. For every $\varepsilon > 0$, there are two models in the family whose cross-entropy loss on the dataset is at most $\varepsilon$, yet whose representations $h$ and $h'$ are not related by any invertible linear map: no invertible matrix $A$ satisfies $h'(x) = A h(x)$ for every input, and the error of the best linear fit of one representation to the other is bounded away from zero. Thus an arbitrarily small training loss on this finite dataset does not force the two representations to be [[Linear identifiability|linearly equivalent]].

> [!notation]
> - $\varepsilon$ — the tolerance on the cross-entropy loss on the dataset.

```quote
Let $k=|\mathcal{Y}|$ and assume $k\geq M+1$.
Consider a dataset of $(\bm{\mathrm{x}},y)$ pairs, where only one label is assigned to each unique input.
Then, we can find two models that obtain an arbitrarily small cross-entropy loss on the data while having representations which are far from being linearly equivalent in the same sense as in Theorem 3.1.
```

## Proof

The source proves the formal version in Appendix C.2: with unembeddings of fixed norm and embeddings aligned to the correct label, increasing the norm drives the predicted probability of each training label to one while the two constructions keep their embeddings fixed and not linearly equivalent.
