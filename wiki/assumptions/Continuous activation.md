---
type: assumption
summary: The activation is a continuous function of one real variable.
axis: architecture
source: "[[mukerjee2026approximation]]"
locator: "Section 2.2.3, Theorem 2.5"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The activation $\varphi$ is a continuous function from $\mathbb{R}$ to $\mathbb{R}$. This is the regularity the non-polynomial characterization assumes; it does not require the activation to be bounded, monotone or sigmoidal.

```quote
We end this subsection with a theorem from Leshno et al., (1993) that provides a necessary and sufficient condition on the activation function $\sigma$ for universal approximation.

Theorem 2.5 ( Leshno et al., (1993) , Theorem 1) . Let $\sigma:\mathbb{R}\to\mathbb{R}$ be continuous. [...]
```

## Remarks

- [[Continuous sigmoidal activation]] and [[Polynomial activation]] both imply this condition: a continuous sigmoidal activation is continuous, and so is a polynomial.
- The condition alone says nothing about approximation: Theorem 2.5 assumes it, and makes the non-polynomial condition necessary and sufficient for density.
