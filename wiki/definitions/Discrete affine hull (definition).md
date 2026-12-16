---
type: definition
kind: object
summary: The attribute combinations whose one-hot concatenations lie in the affine hull of the one-hot concatenations of training attribute combinations.
axis: data
source: "[[mahajan2024compositional]]"
locator: "Section 3.1"
review: draft
---

For a set of attribute vectors in the space of all attribute combinations, the **discrete affine hull** of the set is the set of attribute vectors whose concatenation of one-hot attribute encodings is an affine combination of the concatenated one-hot encodings of the vectors in the set, with the affine coefficients summing to one. The source introduces it for attribute vectors with several categorical attributes, each taking a finite number of values.

```quote
We define the discrete affine hull of a set of attribute vectors $\mathcal{A}=\{z^{(1)},\ldots,z^{(k)}\}$ where $z^{(i)}\in\mathcal{Z}$ as:

$$\mathsf{DAff}(\mathcal{A})=\Big\{z\in\mathcal{Z}\;|\;\exists\;\alpha\in\mathbb{R}^{k},\sigma(z)=\sum_{i=1}^{k}\alpha_{i}\sigma\big(z^{(i)}\big),\sum_{i=1}^{k}\alpha_{i}=1\Big\}$$

In other words, the discrete affine hull of $\mathcal{A}$ consists of all attribute vectors whose one-hot encoding lies in the (regular) affine hull of the one-hot encodings of the attribute vectors of $\mathcal{A}$. This construct helps characterize which new attribute combinations we can extrapolate to.
```

## Remarks

- The source denotes by `\sigma` the concatenation of the one-hot encodings of the attributes of a vector; this wiki reserves $\sigma$ for a standard deviation, so the symbol is kept only inside the quote. The source writes the number of attributes as `m` and the alphabet size as `d`: the set of all attribute combinations has size `d^m`, while the one-hot concatenation for one attribute vector has length `md` (Section 2.1).
- The set is the support of extrapolation for the additive energy models of [[mahajan2024compositional]] and generalizes the affine support studied for additive functions on discrete domains (Section 3.1 and Appendix D.7).
