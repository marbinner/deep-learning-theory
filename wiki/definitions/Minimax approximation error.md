---
type: definition
kind: quantity
summary: The worst-case distance from a target class to an approximating class, measured in a metric or in the uniform norm on the interval.
source: "[[ou2024three]]"
locator: "Definition 1.2"
review: draft
---

Let $(\mathcal{X},\delta)$ be a metric space and let $\mathcal{F}$ and $\mathcal{G}$ be subsets of $\mathcal{X}$. The **minimax approximation error** in approximating $\mathcal{F}$ by $\mathcal{G}$ is

$$\mathcal{A}(\mathcal{F},\mathcal{G},\delta):=\sup_{u\in\mathcal{F}}\inf_{g\in\mathcal{G}}\delta(u,g).$$

When the distance is the uniform norm on the unit interval, it is written $\mathcal{A}_{\infty}(\mathcal{F},\mathcal{G})$.

```quote
Let $(\mathcal{X},\delta)$ be a metric space and $\mathcal{F},\mathcal{G}\subseteq\mathcal{X}$. We define the minimax error in the approximation of elements of $\mathcal{F}$ through elements of $\mathcal{G}$ according to [...] When $\delta=\|\cdot\|_{L^{\infty}([0,1])}$, we shall write $\mathcal{A}_{\infty}(\mathcal{F},\mathcal{G})$ instead of $\mathcal{A}(\mathcal{F},\mathcal{G},\delta)$.
```

> [!notation]
> - $\mathcal{A}(\mathcal{F},\mathcal{G},\delta)$ — the minimax approximation error of $\mathcal{F}$ by $\mathcal{G}$ under the metric $\delta$; the source writes it `A`.
> - $\mathcal{A}_{\infty}(\mathcal{F},\mathcal{G})$ — the minimax approximation error when $\delta$ is the uniform norm on the unit interval.
> - $\mathcal{G}$ — the class of approximating functions.
> - $u$ — a target function in $\mathcal{F}$.
> - $g$ — a function in the approximating class $\mathcal{G}$.
> - $\delta$ — the metric in which the distance between a target and an approximant is measured.

## Remarks

- The quantity is a property of the two function classes and the metric, not of a trained network: the infimum is over all functions in $\mathcal{G}$, and the supremum is over all targets in $\mathcal{F}$.
- This is the worst-case version of the approximation error of a single target and class; the source uses it to compare quantized network classes with unit balls of function spaces.
