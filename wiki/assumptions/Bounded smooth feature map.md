---
type: assumption
summary: The feature of one neuron is bounded by a constant and is smooth in the neuron parameter, uniformly in the input.
axis: architecture
source: "[[chizat2022mean]]"
locator: "Section 5.1, Proposition 5.1"
models: ["[[Two-layer network]]"]
review: draft
---

For the two-layer risk, the feature $\upsilon(x;\theta)$ of one neuron with parameter $\theta$ on input $x$ (the source's feature map) satisfies $|\upsilon(x;\theta)|\le M_\upsilon$ for all inputs $x$ and parameters $\theta$, for some constant $M_\upsilon>0$, and is smooth in $\theta$ uniformly in $x$, with bounded derivatives.

> [!notation]
> - $\upsilon$ — the feature of one neuron with parameter $\theta$ on input $x$.
> - $M_\upsilon$ — the bound on the feature $\upsilon$.

```quote
Assume that $\ell$ is the square or the logistic loss, that $|\Phi|$ is bounded by $K>0$ and that $\Phi$ smooth in $x$, uniformly in $z$.
```

## Remarks

- The source writes the input as `z`, the neuron parameter as `x`, the feature as `\Phi`, and its bound as `K`; this note writes the input as $x$, the neuron parameter as $\theta$, the feature as $\upsilon$, and its bound as $M_\upsilon$, to agree with [[Mean-field limit (definition)]] and to avoid the wiki's kernel symbol $K$.
- The bound is a real restriction on the architecture: the vanilla two-layer network feature `a\varphi(b^\top x)` of [[Two-layer network]] is unbounded and is not covered by the source's Proposition 5.1, and for ReLU it is also not smooth ([[chizat2022mean]], Section 5.1, "Limitations of this approach"). The source says its boundedness assumption is only for an easy quantitative bound on the log-Sobolev constant, and mentions a Lyapunov criterion that can relax it.
