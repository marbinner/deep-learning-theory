---
type: assumption
summary: The target is a continuous real-valued function on a compact subset of the input space.
axis: target
source: "[[mukerjee2026approximation]]"
locator: "Section 2.2"
review: draft
---

The target $f^\star$ is a continuous real-valued function on a compact subset $\mathcal{K}$ of $\mathbb{R}^d$. Nothing is assumed of its smoothness beyond continuity: it need not be differentiable, and no bound on its derivatives or on its Fourier transform is assumed.

> [!notation]
> - $\mathcal{K}$ — the compact subset of $\mathbb{R}^d$ on which the target is approximated.

```quote
For functions $f:\mathbb{R}^{d}\to\mathbb{R}$ and a measurable set $D\subset\mathbb{R}^{d}$, define [...] We denote by $C(K)$ the set of continuous functions on a compact set $K$. Then $\|f\|_{\infty,\,K}$ is the uniform norm on $C(K)$.
```

## Remarks

- The survey states the sigmoidal theorem on the unit cube and describes the general result on compact subsets; the survey states the sigmoidal theorem on the unit cube and its history section names the original works.
- Compactness makes the target bounded and uniformly continuous on $\mathcal{K}$, which is what approximation in the supremum norm needs. A continuous function on a non-compact set can be unbounded, and no finite network approximates it uniformly there.
- The condition says nothing about how the target is sampled or labelled: it is a condition on the function alone.
