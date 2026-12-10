---
type: result
summary: Two models of the canonical discriminative family that assign the same conditional distribution to the targets have representations and context maps that differ by invertible linear transformations.
rigor: proved
kind: theorem
provenance: published
source: "[[roeder2021linear]]"
locator: "Theorem 1"
assumes: ["[[Canonical discriminative model family]]", "[[Diversity of the targets for a given input]]"]
shows: ["[[Linear identifiability]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let two models be members of the [[Canonical discriminative model family]], with parameters $\theta$ and $\theta'$, representations $h$ and $h'$ and context maps $c$ and $c'$, and suppose that [[Diversity of the targets for a given input|the targets are diverse enough]] for the two context maps. If the two models assign the same conditional distribution to the target for every input and every set of candidate targets, then they are [[Linear identifiability|linearly identifiable]]: there are invertible matrices $A$ and $G$ with

$$h'(x) = A\,h(x), \qquad c'(y) = G\,c(y)$$

for every input $x$ and every target $y$.

```quote
#### Theorem 1 . Under the diversity condition above, models in the family defined by Equation (1) are linearly identifiable. That is, for any $\bm{\theta}^{\prime},\bm{\theta}^{*}\in\Theta$, and ${\mathbf{f}}^{*},{\mathbf{f}}^{\prime},{\mathbf{g}}^{*},{\mathbf{g}}^{\prime},p^{*},p^{\prime}$ defined as in Section 1, $\displaystyle p^{\prime}=p^{*}\;\;\implies\;\;\bm{\theta}^{\prime}\stackrel{{\scriptstyle\text{\scalebox{.75}{L}}}}{{\sim}}\bm{\theta}^{*}.$ (4)
```

## Proof

In the source, Section 3.2. For a pair of candidate targets $y_1$ and $y_2$ in the set for an input $x$, the log ratio of the two model probabilities is equal for the two models, and the normalizing constants cancel. This gives $(c(y_1) - c(y_2))^\top h(x) = (c'(y_1) - c'(y_2))^\top h'(x)$; collecting $M$ pairs whose differences are independent and inverting the resulting matrices gives $h'(x) = A\,h(x)$ with $A$ invertible. Appendix C does the same for the context map.

## Remarks

The theorem concerns two models that assign exactly the same distribution. The source's experiments measure how close to that limit the representations of trained models come as the dataset, the capacity or the optimization grows, which is evidence about the approach to the limit, and which the source presents as support for the theorem.

The linear map is not required to be close to the identity, and the theorem does not identify the parameters of a deep network, which the source says is not reasonably satisfiable for a deep network. Its content is that the representation is determined up to an invertible linear map, so a reader of one model can read another after estimating that map.
