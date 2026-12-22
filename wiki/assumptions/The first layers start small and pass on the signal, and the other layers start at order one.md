---
type: assumption
summary: "At initialization the first few layers of a network have the size of a small scale, the others are of order one, and the product of all layers has a positive overlap with the direction of the input-label correlation."
axis: initialization
source: "[[rawal2026theory]]"
locator: "Assumption 4.1, Section 4.1"
review: draft
---

Let $q_0 = \mathbb{E}[y x] / \lVert \mathbb{E}[y x] \rVert$ be the direction of the correlation between label and input, and let $\alpha > 0$ be a small scale. For a number $r \ge 1$ of layers and constants that do not depend on $\alpha$, the initial weights satisfy the following.

- For $l \le r$, the largest singular value of $W^{(l)}$ is of order $\alpha$, and so is the factor by which layer $l$ changes the length of the signal, $\lVert W^{(l)} \cdots W^{(1)} q_0 \rVert / \lVert W^{(l-1)} \cdots W^{(1)} q_0 \rVert$.
- For $l > r$, the singular values of the hidden layers and the norm of the output layer are of order one.
- The product of all layers has a positive overlap with the signal, $W^{(L)} \cdots W^{(1)} q_0 \ge c \, \alpha^r$ for a constant $c > 0$.

```quote
every singular value of $W_{j}$ lies in $[c,C]$ for $r<j<L$; when $r<L$, the readout satisfies $\|W_{L}\|_{F}\in[c,C]$; [...] Note that Assumption 4.1 places conditions only on initialization. It is also deterministic. [...] The overlap bound (Assumption 4.1c) is a nondegeneracy condition, not a high-probability claim;
```

> [!notation]
> - $q_0$ — the unit vector along the correlation of label and input.
> - $\alpha$ — the scale of the initialization.
> - $r$ — the number of layers, counted from the input, that start small.
> - $c$ — a positive constant that does not depend on $\alpha$.

## Remarks

- Orthogonal or Gaussian weight matrices satisfy the first two items when the first $r$ of them are multiplied by $\alpha$; for Gaussian ones the constants may depend on the draw and on the width.
- The third item also fixes a sign, which a random draw can have the other way round. The source calls the item a condition of nondegeneracy and does not claim that it holds with high probability.
- With $r = L$ every layer starts small, which is a [[Small initialization of the weights|small initialization]] in the usual sense.
