---
type: assumption
summary: The scale of the initialization goes to zero at fixed sizes, and only then do the number of terms and the number of target components go to infinity with a fixed ratio.
axis: regime
source: "[[yarotsky2026vanishing]]"
locator: "Section 5, Theorems 2 and 3"
review: draft
---

Two limits are taken, one after the other. First the scale $\alpha$ of the initialization goes to zero with the number $m$ of terms of the model and the number $N$ of components of the target, which is the length of its sides, fixed. Then $N \to \infty$ with $m / N \to \gamma$ for a constant $0 < \gamma < \infty$.

```quote
Importantly, the limits are taken sequentially: first $\sigma\to 0$ at fixed $p,H_{p}$, and then $p\to\infty$.
```

> [!notation]
> - $\alpha$ — the scale of the initialization.
> - $N$ — the length of each side of the tensor.
> - $\gamma$ — the limit of the ratio of the number of terms of the model to the number of components of the target.

## Remarks

The source does not say how small $\alpha$ has to be for a given $N$. It says that a condition of this kind would need control of activations that come closer and closer together (Section 7).
