---
type: assumption
summary: The initial and trained weight matrices of every layer have bounded operator norms, with the initialization bound delta small.
axis: initialization
source: "[[wang2023plateau]]"
locator: "Theorem 1, Section 3"
review: draft
---

There exist bounds $\delta > 0$ and $V_{\max} > 0$ such that for every layer $l$,

$$\lVert W^{(l)}_0 \rVert \le \delta, \qquad \lVert W^{(l)}_T \rVert \le V_{\max},$$

where $W^{(l)}_0$ and $W^{(l)}_T$ are the weight matrices of layer $l$ at initialization and after training, and $\lVert \cdot \rVert$ is the operator norm. The scale $\delta$ is small, as the source's theorem bound makes precise.

```quote
Suppose the network is defined as in Equation (1) and suppose the weights satisfy $\left\|V^{(0)}_{i}\right\|\leq\delta,\left\|V^{(T)}_{i}\right\|\leq V_{\max}\ $ for all layers $i\in[r].$
```

> [!notation]
> - $\delta$ — the norm bound on the initialized weight matrices.
> - $V_{\max}$ — the norm bound on the trained weight matrices.
> - $T$ — the end of training.

## Remarks

- This is the weight condition of [[wang2023plateau]], Theorem 1. The same letter $\delta$ is used there as the initialization scale.
- The source notes that the initialization bound is small because the network is scaled; the trained weights may be much larger.
