---
type: definition
kind: property
summary: A class of networks has the universal approximation property when every continuous target on a compact set can be approximated to any accuracy by a network in the class.
source: "[[mukerjee2026approximation]]"
locator: "Section 1 and Section 2.2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

A family $\mathcal{F}$ of functions has the **universal approximation property** on a class of targets if for every target $f^\star$ in the class and every accuracy $\varepsilon > 0$ there is a function $f \in \mathcal{F}$ with

$$\lVert f - f^\star \rVert < \varepsilon .$$

For networks on $\mathbb{R}^d$ the norm is usually the supremum norm on a compact set $\mathcal{K}$, $\lVert f - f^\star \rVert = \sup_{x \in \mathcal{K}} \lvert f(x) - f^\star(x) \rvert$, and the class of targets is the continuous functions on $\mathcal{K}$. The property concerns the closure of the set of functions that the networks compute, not the networks that training produces.

> [!notation]
> - $\varepsilon$ — the accuracy of the approximation.
> - $\mathcal{K}$ — the compact subset of $\mathbb{R}^d$ on which the target is approximated.

```quote
Universal Approximation Theorems (UATs) answer the above questions by making the expressivity of neural nets mathematically precise. They show that, under mild assumptions on the activation function $\sigma$, neural networks are dense in suitable function spaces, typically continuous functions on compact subsets of $\mathbb{R}^{d}$ with respect to the uniform norm, $L^{p}$ spaces, or Sobolev spaces.
```

## Remarks

- The property is about existence: a network whose weights reach the accuracy is allowed to depend on the target and on $\varepsilon$.
- It is a property of a function class, so it names no part of the setup by itself. A result that shows it names the architecture and the target class separately.
- Approximation on every compact set is stronger than approximation on one fixed compact set.
