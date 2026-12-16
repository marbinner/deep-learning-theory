---
type: assumption
summary: "The initial weight vector lies strictly within Euclidean distance one of the target weight vector."
axis: initialization
source: "[[yehudai2020learning]]"
locator: "Theorem 5.3"
models: ["[[Learning a single neuron]]"]
review: draft
---

The initial weight vector satisfies

$$\lVert w_0 - v \rVert^2 < 1,$$

where $v$ is the weight vector of the target neuron.

```quote
(Gradient Descent) Assume that $\|\mathbf{w}_{0}-\mathbf{v}\|^{2}<1$. Let $\eta\leq\frac{\lambda}{2c}~$ for $\lambda=\min\left\{1,\frac{\alpha^{4}\beta\gamma^{2}}{210}\right\}$ and $c=c_{1}^{2}c_{2}^{4}$. Running gradient descent with step size $\eta$, we have that for every $T>0$, after $T$ iterations:
```

> [!notation]
> - $v$ — the weight vector of the target neuron.

## Remarks

- The source writes the initial vector as `\mathbf{w}_0`, the target as `\mathbf{v}` and the distance as $\lVert \cdot \rVert$; this note writes them $w_0$, $v$ and $\lVert \cdot \rVert$.
- The gradient flow part of the same theorem assumes $\lVert w(0) - v \rVert^2 < 1$, and a Gaussian initialization of small enough variance satisfies this with probability close to one half (Lemma 5.1).
