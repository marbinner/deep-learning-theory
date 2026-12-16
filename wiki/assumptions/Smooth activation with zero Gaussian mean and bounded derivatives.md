---
type: assumption
summary: The activation has zero mean under the standard normal distribution, is continuous and piecewise differentiable, and its first three derivatives are bounded.
axis: architecture
source: "[[dandi2023how]]"
locator: "Assumption 4 and Assumption 5"
review: draft
---

The activation $\varphi$ of the network has zero Hermite coefficient of degree zero, that is, $\mathbb{E}[\varphi(G)] = 0$ for a standard normal $G$. It is continuous and differentiable except possibly at a finite set of points, and its first three derivatives are bounded on $\mathbb{R}$.

```quote
The teacher function $f^{\star}$ and the student activation $\sigma$ both have their zero-th Hermite coefficient equal to 0.
[...]
Both the student activation $\sigma$ and $g^{*}$ are continuous, and differentiable except possibly on a finite set of points. Further, the first two derivatives of $g^{\star}$ and the first three derivatives of $\sigma$ are bounded in $\mathbb{R}$.
```

> [!notation]
> - $G$ — a standard normal random variable.

## Remarks

- The source states this for the student activation $\sigma$ together with the teacher (written `g^{\star}`); the part on the teacher is recorded in [[Multi-index teacher with a finite number of directions]].
- The source writes the activation as `\sigma`; this note writes $\varphi$, as the wiki's notation does.
- Unlike [[Smooth centered activation with nonzero linear Hermite coefficient]], this condition does not require the covariance $\mathbb{E}[G\varphi(G)]$ to be nonzero.
