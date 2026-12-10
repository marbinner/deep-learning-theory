---
type: assumption
summary: The activation is a continuous function of one real variable.
axis: architecture
source: "[[mukerjee2026approximation]]"
locator: "Section 2.2.3, Theorem 2.5"
review: draft
---

The activation $\varphi$ is a continuous function from $\mathbb{R}$ to $\mathbb{R}$. This is the regularity the non-polynomial characterization assumes; it does not require the activation to be bounded, monotone or sigmoidal.

```quote
We end this subsection with a theorem from Leshno et al., (1993) that provides a necessary and sufficient condition on the activation function $\sigma$ for universal approximation.

Theorem 2.5 ( Leshno et al., (1993) , Theorem 1) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be continuous. [...]
```

## Remarks

- [[Continuous sigmoidal activation]] and [[Polynomial activation]] both imply this condition: a continuous sigmoidal activation is continuous, and so is a polynomial.
- The condition alone says nothing about approximation; it is one half of the characterization in [[A non-polynomial activation makes a single hidden layer a universal approximator]].
