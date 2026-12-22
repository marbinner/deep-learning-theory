---
type: assumption
summary: "All weights of a two-layer ReLU network start small, at a size set by the accuracy to be reached. Both signs of the output weights are common, and no unit makes more than 120 degrees with the direction that its sign selects."
axis: initialization
source: "[[tsikouras2026sgd]]"
locator: "Assumption 1, Section 2; Corollary C.1"
review: draft
---

The teacher is $\beta v^\top x$ for a unit vector $v$ and $\beta > 0$. Unit $j$ of the network has the weight vector $w_j$ and the output weight $a_j$, whose sign at the start is $s_j$. For an accuracy $\varepsilon$, let $p_0 = c_0 \beta \varepsilon^4 / \sqrt m$ with a universal constant $c_0 > 0$. At the start:

- $\lvert a_j \rvert$ and $\lVert w_j \rVert$ lie between $\sqrt{p_0}$ and $\tfrac54 \sqrt{p_0}$, and need not be equal;
- between a quarter and three quarters of the signs are positive;
- the direction $w_j / \lVert w_j \rVert$ has an inner product of at least $-\tfrac12$ with $s_j v$.

The start does not depend on the data or on the order in which examples are drawn.

```quote
Fix $s_{j}\in\{-1,+1\}$ and $S_{s}=\{j:s_{j}=s\}$ with $m/4\leq|S_{s}|\leq 3m/4$. Initialize [...] The two layer magnitudes may vary independently, so the initialization need not be balanced. The initialization is independent of the dataset and sampled indices.
```

> [!notation]
> - $\beta$ — the length of the vector of the linear teacher.
> - $v$ — the direction of the linear teacher, a unit vector.
> - $a_j$ — the output weight of unit $j$.
> - $s_j$ — the sign of the output weight of unit $j$ at the start.
> - $\varepsilon$ — the accuracy that the training is meant to reach.
> - $p_0$ — the scale of the product of the two weights of a unit at the start.
> - $c_0$ — a universal constant.

## Remarks

- Random signs, uniform random directions and random sizes in the given range meet the condition with high probability when $d$ is at least of the order of $\log m$ and $m$ is large (Corollary C.1). Nobody has to know the teacher for this.
- The size of the start goes to zero with the accuracy. [[Initialization at a vanishing scale]] is the limit.
