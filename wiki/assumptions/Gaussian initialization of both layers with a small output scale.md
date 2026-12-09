---
type: assumption
summary: Both layers of a two-layer network start from independent Gaussian entries with variances inversely proportional to the width, both are trained, and the output enters the loss multiplied by a small coefficient.
axis: initialization
source: "[[cao2021understanding]]"
locator: "Section 3.2 and Algorithm 1"
review: draft
---

Both layers of the two-layer network are initialized with independent Gaussian entries of mean zero, with variances inversely proportional to the width, and both are trained. The output of the network enters the loss multiplied by a small coefficient, which keeps the first predictions small.

```quote
where $\theta$ is a small coefficient to control the effect of initialization [...] Generate each entry of $\mathbf{W}_{1}^{(0)}$ and $\mathbf{W}_{2}^{(0)}$ from $N(0,2/m)$ and $N(0,1/m)$ respectively.
```

## Remarks

- In the source's notation the network is `\sqrt{m}\cdot\mathbf{W}_{2}\sigma(\mathbf{W}_{1}\mathbf{x})`, the entries of the two weight matrices are drawn from `N(0,2/m)` and `N(0,1/m)`, and the loss compares the labels with `\theta f` for a small coefficient `\theta`. The source calls the scheme He initialization.
- The coefficient is tied to the accuracy that the result asks for: the smaller the error allowed at the end, the smaller the coefficient.
