---
type: assumption
summary: The activation is not a polynomial.
axis: architecture
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.5"
review: draft
---

The activation $\varphi$ is not a polynomial: there is no polynomial $p$ such that $\varphi(t) = p(t)$ for every $t \in \mathbb{R}$. The condition is about the function itself, not about its values on a null set; the survey states the characterization for a continuous activation, so a change on a null set is not at issue.

```quote
We end this subsection with a theorem from Leshno et al., (1993) that provides a necessary and sufficient condition on the activation function $\sigma$ for universal approximation.

Theorem 2.5 ( Leshno et al., (1993) , Theorem 1) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be continuous. Then the set of $1$-layer feedforward networks is dense in $C([0,1]^{d})$ with respect to the uniform norm if and only if $\sigma$ is not a polynomial.
```

## Remarks

- The condition is not a regularity condition: a discontinuous function can be non-polynomial, and [[Continuous activation]] is assumed separately in the theorem.
- [[Polynomial activation]] is its negation; the two conditions cannot both hold, and the theorem says that one of them is necessary and sufficient for universal approximation.
