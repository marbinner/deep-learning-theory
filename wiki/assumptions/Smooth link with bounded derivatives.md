---
type: assumption
summary: The link of a multi-index target is continuous with bounded first two derivatives.
axis: target
source: "[[dandi2023how]]"
locator: "Assumption 5"
review: draft
---

The link $g$ of the target is continuous and differentiable except possibly on a finite set of points, and its first two derivatives are bounded on $\mathbb{R}$. This is the smoothness the source needs of the target, stated there together with the smoothness of the activation, which is [[Smooth activation with zero Gaussian mean]] here.

```quote
We shall also need a smoothness assumption: [...] Both the student activation $\sigma$ and $g^{*}$ are continuous, and differentiable except possibly on a finite set of points. Further, the first two derivatives of $g^{\star}$ and the first three derivatives of $\sigma$ are bounded in $\mathbb{R}$.
```

> [!notation]
> - $g$ — the link function of the target, a function of the $r$ relevant directions.
> - $r$ — the number of relevant directions of the target.

## Remarks

- The source writes the link as `g^*`; this note writes $g$, the symbol that [[Multi-index model (definition)]] gives the link of a multi-index target.
- The condition restricts the target only. It is stated for the link of a multi-index target, and for a single-index target it is the usual smoothness of the link.
- The source says the condition can be relaxed to polynomially bounded derivatives, and shows it in the proof of its staircase theorem (Appendix B.1).
