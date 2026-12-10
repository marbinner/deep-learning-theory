---
type: assumption
aliases: [Sample size above the dimension in phase retrieval]
summary: The number of samples in the phase retrieval problem is large relative to the dimension, at least on the order of d log d.
axis: regime
source: "[[wang2021quickly]]"
locator: "Section 3.2"
review: draft
---

The number $n$ of samples in the phase retrieval problem is large relative to the input dimension $d$: it satisfies $n \gtrsim d \log d$. The source states this as the condition under which the Hessian of the phase retrieval objective is positive definite in the benign region, so that the objective is locally strongly convex there.

```quote
It is known that as long as the number of samples is sufficiently large, i.e. $n\gtrsim d\log d$, there exists a constant $\vartheta>0$ such that the Hessian satisfies $\nabla^{2}f(w)\succeq\vartheta I_{d}$ for all $w\in\mathbbm{B}_{\zeta}(\pm w_{*})$ with high probability [...] So in this paper we consider the case that the local strong convexity holds in the neighborhood $\mathbbm{B}_{\zeta}(\pm w_{*})$.
```

## Remarks

- The condition is what makes the second stage of the analysis — linear convergence inside the benign region — valid; it rests on an existing local strong convexity result rather than new analysis.
- [[Heavy ball momentum enters the benign region of phase retrieval faster than gradient descent]] holds under it.
