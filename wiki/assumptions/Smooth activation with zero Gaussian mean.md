---
type: assumption
summary: The activation is continuous with bounded first three derivatives and has zero mean under the standard normal distribution.
axis: architecture
source: "[[dandi2023how]]"
locator: "Assumptions 4 and 5"
review: draft
---

The activation $\varphi$ of the network is continuous and differentiable except possibly on a finite set of points, its first three derivatives are bounded on $\mathbb{R}$, and its mean under the standard normal distribution vanishes: $\mathbb{E}[\varphi(G)] = 0$ for $G \sim \mathcal{N}(0,1)$.

```quote
The teacher function $f^{\star}$ and the student activation $\sigma$ both have their zero-th Hermite coefficient equal to 0. [...] Both the student activation $\sigma$ and $g^{*}$ are continuous, and differentiable except possibly on a finite set of points. Further, the first two derivatives of $g^{\star}$ and the first three derivatives of $\sigma$ are bounded in $\mathbb{R}$.
```

> [!notation]
> - $G$ — a standard normal random variable.

## Remarks

- The source writes the activation as `σ`; this note writes $\varphi$, because $\sigma$ is a standard deviation in this wiki.
- The source states the smoothness for the activation and the link of the target together, in one assumption, and the vanishing mean for the target and the activation together in another. This note keeps the part about the activation, and [[Smooth link with bounded derivatives]] carries the smoothness of the target. The target's vanishing zero-th Hermite coefficient follows from its [[Leap index|leap index]] being at least one, so it is not a condition of its own.
- The source says the smoothness can be relaxed to polynomially bounded derivatives, and it calls the vanishing mean unrestrictive because the leap index is at least one and the network is set up to output zero at initialization (Appendix B.1).
