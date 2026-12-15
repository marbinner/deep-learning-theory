---
type: definition
kind: object
summary: A direction in the token representation space in which every counterfactual difference of the two output tokens of a concept lies.
source: "[[park2023linear]]"
locator: "Definition 2.1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a [[softmax language model]] have unembedding vectors $g(v)$, and let $c$ be a [[concept variable]] with counterfactual output pairs $\{v(0), v(1)\}$. An **unembedding concept direction** $\bar g_c$ is a vector such that

$$g(v(1)) - g(v(0)) \in \{\alpha \bar g_c : \alpha > 0\}$$

for every counterfactual pair of the concept, almost surely. It is a direction rather than a subspace because the sign of the difference matters: the difference from "king" to "queen" points the opposite way from the difference from "woman" to "man". If it exists, it is unique up to positive scaling.

```quote
We say that $\bar{\gamma}_{W}$ is an unembedding representation of a concept $W$ if $\gamma(Y(1))-\gamma(Y(0))\in\ConeOp(\bar{\gamma}_{W})$ almost surely. [...] The unembedding representation (if it exists) is unique up to positive scaling, consistent with the linear subspace hypothesis that concepts are represented as directions.
```

> [!notation]
> - $\bar g_c$ — the unembedding concept direction of the concept variable $c$.
> - $\alpha$ — a positive scale along the cone of a concept direction.

## Remarks

The source calls this an *unembedding representation* and writes it `\bar{\gamma}_{W}`. It writes the cone of a vector `v` as `\ConeOp(v)=\{\alpha v:\alpha>0\}`, which this note writes out.

The definition is relative to a choice of unembedding vectors. A [[softmax language model]] identifies them only up to an invertible affine transformation, so the direction is a direction in the space as the model represents it.

This direction is what the subspace notion of the [[Linear representation hypothesis|linear representation hypothesis]] says a concept's representation is: the differences of all counterfactual pairs of a concept point the same way.
