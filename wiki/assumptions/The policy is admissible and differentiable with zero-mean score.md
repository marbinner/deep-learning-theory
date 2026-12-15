---
type: assumption
summary: The policy is supported on the state-dependent admissible orders, is differentiable, has finite score second moment and zero conditional mean score.
axis: algorithm
source: "[[amiri2026delay]]"
locator: "Section 3.2"
about: ["[[Credit assignment with delayed rewards]]"]
review: draft
---

For every state, the policy's support lies in the state-dependent admissible interval of orders, the policy is differentiable in its parameters with uniformly bounded expected squared score norm, and the score has zero conditional mean given the state; where the admissible interval is a single point, the score is zero.

```quote
Our results hold for any policy class whose support respects the state-dependent capacity constraint (2). Specifically, for every state $s$, the policy $\pi_{\theta}(\,\cdot\mid s)$ must be supported in $\mathcal{A}(s)$ and differentiable in $\theta$ with $\sup_{t\geq 1}\mathbb{E}[\lVert\psi_{t}\rVert^{2}]<\infty$ and such that differentiation under the integral sign is permissible, so that $\mathbb{E}[\psi_{t}\mid S_{t}]=0$. Where $\mathcal{A}(s)=\{0\}$, i.e., $P_{t}=U$, we set $\psi_{t}=0$.
```

## Remarks

- The source defines the state-dependent admissible interval by a capacity on the inventory position, from zero to capacity minus the on-hand inventory plus outstanding orders ([[amiri2026delay]], Section 3.1).
