---
type: assumption
summary: "Conditioned on the label the input coordinates are independent, one coordinate is linearly separable with margin at least one, the others are not linearly separable, and at least one other perfectly predicts the label."
axis: [data, target]
source: "[[morwani2023simplicity]]"
locator: "Section 4.1 and Theorem 4.1"
review: draft
---

The joint distribution of input $x\in\mathbb{R}^d$ and label $y\in\{-1,1\}$ is an independent features model, $p(x,y)=r(y)\prod_{i=1}^d q_i(x_i\mid y)$. One coordinate, say $x_1$, is separable by a linear boundary with margin $\gamma\ge 1$; no other coordinate is linearly separable; and at least one other coordinate has disjoint conditional supports for the two labels, so the data can be classified perfectly without $x_1$. The density and support are bounded.

```quote
We consider datasets in the independent features model (IFM), where the joint distribution over $(x,y)$ satisfies $p(x,y)=r(y)\prod^{d}_{i=1}q_{i}(x_{i}|y)$, i.e, the features are distributed independently conditioned on the label $y$.
[...]
One of the coordinates (say, the $1^{\textrm{st}}$ coordinate WLOG) is separable by a linear decision boundary with margin $\gamma$
[...]
The dataset can be perfectly classified even without using the linear coordinate.
[...]
For any dataset in the IFM model with bounded density and bounded support, satisfying the above conditions and
$\gamma\geq 1$, if gradient flow for 1-hidden layer FCN under rich initialization in the infinite width limit with cross entropy loss converges and satisfies the technical conditions in Theorem E.1
```

> [!notation]
> - $r$ — the label distribution.
> - $q_i$ — the conditional distribution of coordinate $i$ given the label.
> - $\gamma$ — the margin of the linearly separable coordinate.

## Remarks

The source assumes axis-aligned features for convenience and states that the results also hold for any rotation of the dataset. The margin condition $\gamma\ge 1$ and the bounded-density and bounded-support conditions are stated in the hypotheses of Theorem 4.1 rather than in the bulleted list of Section 4.1.
