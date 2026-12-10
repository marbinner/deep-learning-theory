---
type: assumption
summary: The activation is an algebraic polynomial.
axis: architecture
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.5"
implies: ["[[Continuous activation]]"]
review: draft
---

The activation $\varphi$ is an algebraic polynomial of some degree $k$: there is a polynomial $p$ of degree $k$ such that $\varphi(t) = p(t)$ for every $t \in \mathbb{R}$.

```quote
We end this subsection with a theorem from Leshno et al., (1993) that provides a necessary and sufficient condition on the activation function $\sigma$ for universal approximation.

Theorem 2.5 ( Leshno et al., (1993) , Theorem 1) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be continuous. Then the set of $1$-layer feedforward networks is dense in $C([0,1]^{d})$ with respect to the uniform norm if and only if $\sigma$ is not a polynomial.
```

## Remarks

- A polynomial is continuous, so this condition implies [[Continuous activation]]; it is incompatible with [[Non-polynomial activation]].
- The degree $k$ is part of the condition: a finite sum of units with a degree-$k$ activation is a polynomial of total degree at most $k$.
