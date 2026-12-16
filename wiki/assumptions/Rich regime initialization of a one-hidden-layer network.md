---
type: assumption
summary: "The first-layer parameters of each hidden unit are uniform on the sphere, the output weights are plus or minus one, and the network output is scaled by one over the width."
axis: initialization
source: "[[morwani2023simplicity]]"
locator: "Section 3.2"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

At initialization each hidden unit's first-layer weight and bias are drawn uniformly from the sphere $\mathbb{S}^d$, each output weight is drawn uniformly from $\{-1,1\}$, and the network output is scaled down by $1/m$.

```quote
In rich regime initialization, for any $i\in[m]$, the parameters $(\bar{w}(i,.),\bar{b}(i)$) of the first layer are sampled from a uniform distribution on ${\mathbb{S}}^{d}$, each $\bar{a}(i)$ is sampled from $\textit{Unif}\{-1,1\}$, and the output of the network is scaled down by $\frac{1}{m}$.
```

> [!notation]
> - $\bar w$ and $\bar b$ — the first-layer parameters of a hidden unit.
> - $\bar a$ — the output weights.

## Remarks

The source says this is roughly equivalent to Xavier initialization when $m\gg d$; it contrasts this rich regime with the lazy initialization of Section 3.2.
