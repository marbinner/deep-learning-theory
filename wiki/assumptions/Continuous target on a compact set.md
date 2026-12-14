---
type: assumption
summary: The target is a continuous real-valued function on a compact subset of the input space.
axis: target
source: "[[mukerjee2026approximation]]"
locator: "Section 2.2"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The target $f^\star$ is a continuous real-valued function on a compact subset $\mathcal{K}$ of $\mathbb{R}^d$. Nothing is assumed of its smoothness beyond continuity: it need not be differentiable, and no bound on its derivatives or on its Fourier transform is assumed.

> [!notation]
> - $\mathcal{K}$ — the compact subset of $\mathbb{R}^d$ on which the target is approximated.

```quote
For functions $f:\mathbb{R}^{d}\to\mathbb{R}$ and a measurable set $D\subset\mathbb{R}^{d}$, define [...] We denote by $C(K)$ the set of continuous functions on a compact set $K$. Then $\|f\|_{\infty,\,K}$ is the uniform norm on $C(K)$.
```

## Remarks

- The survey states its theorems on the unit cube and, in its history section, describes the original works on compact subsets: Cybenko's density is stated there on compact subsets of $\mathbb{R}^{d}$ and Leshno et al.'s characterization on compact sets.
- Compactness makes the target bounded and uniformly continuous on $\mathcal{K}$, which is what approximation in the supremum norm needs. A continuous function on a non-compact set can be unbounded; a network whose activation is bounded, as the sigmoidal activations of [[Bounded measurable sigmoidal activation]] are, is itself bounded and cannot approximate such a target uniformly, but with an unbounded activation such as the ReLU it can: the survey names the ReLU among the activations of its networks (1), and a finite ReLU network computes the unbounded target $f(x) = x$ on $\mathbb{R}$ exactly.
- The condition says nothing about how the target is sampled or labelled: it is a condition on the function alone.
