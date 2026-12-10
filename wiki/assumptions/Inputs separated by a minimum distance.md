---
type: assumption
summary: Every pair of training inputs is at least a fixed distance delta apart, and every input has norm at most one.
axis: data
source: "[[rajput2021]]"
locator: "Assumption 2"
review: draft
---

The training inputs $x_1, \dots, x_n$ are **$\delta$-separated** in the normalized-minimum-distance sense: every input has Euclidean norm at most one,

$$\lVert x_i \rVert \le 1,$$

and every pair of distinct inputs is at least $\delta$ apart,

$$\lVert x_i - x_j \rVert \ge \delta \quad \text{for every } i \ne j .$$

> [!notation]
> - $\delta$ — the minimum distance between two training inputs, a positive number at most $1/2$.

```quote
(Normalized minimum distance) All the feature vectors in the dataset, $\{{\bm{x}}_{i}\}_{i=1}^{n}$ satisfy $\|{\bm{x}}_{i}\|\leq 1$ and

$\displaystyle\forall i\neq j$ $\displaystyle:\|{\bm{x}}_{i}-{\bm{x}}_{j}\|\geq\delta.$
```

## Remarks

- The source states two forms of separation and calls a dataset that meets either **$\delta$-separated**: this angular separation (Assumption 1),

$$\arccos\left(\frac{x_i^\top x_j}{\lVert x_i \rVert \, \lVert x_j \rVert}\right) \ge \delta \quad \text{for every } i \ne j,$$

and the normalized minimum distance above (Assumption 2). The two are roughly equivalent when the inputs lie on the unit sphere. A result that needs one form names it; this note states the minimum-distance form.
- The bound $\lVert x_i \rVert \le 1$ is a normalization: the source says its results extend to any bounded dataset by rescaling the first-layer weights and biases.
- Separation rules out inputs that are arbitrarily close together. As the minimum distance $\delta$ shrinks, the bounds that a result states in terms of $\delta$ grow.
