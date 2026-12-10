---
type: assumption
summary: Every hidden weight vector starts as an independent draw from a centred Gaussian whose covariance is one over the target width times the identity.
axis: initialization
source: "[[safran2018spurious]]"
locator: "Section 3, footnote 1"
review: draft
---

Each hidden weight vector $w_i$ of the [[Two-layer ReLU network with a unit readout|trained network]] starts as an independent draw from a centred Gaussian,

$$w_i \sim \mathcal{N}\left(0, \frac{1}{q} I_d\right),$$

where $q$ is the width of the [[Realizable target of a two-layer ReLU network|target]] and $d$ is the input dimension. The draws are independent of each other and of the training data.

```quote
We used standard Xavier initialization: Each weight vector $\mathbf{w}_{i}$ was samples i.i.d. from a Gaussian distribution in $\mathbb{R}^{k}$, with zero mean and covariance $\frac{1}{k}I$.
```

## Remarks

- The source writes the target width, which is also the input dimension in its theorem, as `k`; this note writes the target width $q$ and the input dimension $d$. The source says "standard Xavier initialization", but the distribution is Gaussian with covariance $(1/k) I$, not the uniform distribution of Glorot and Bengio; the note records the distribution as the source states it.
- The scaling keeps each unit at a fixed scale: for a standard Gaussian input and an independent $w_i$ with covariance $(1/q) I_d$, the pre-activation $w_i^\top x$ has variance $d/q$, which is one in the source's setting $d = q$. The sum of the $q$ units then has the same scale as the target, so the initial loss does not vanish as the width grows.
- An empirical result that assumes this condition was run at these initializations only; it says nothing about a landscape under another initialization. The statement that uses it records that as part of the method.