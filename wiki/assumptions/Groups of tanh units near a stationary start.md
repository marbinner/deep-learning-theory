---
type: assumption
summary: "Specify each group's initial mean activation on two training inputs, vary the activation difference near zero and leave the third coordinate free."
axis: initialization
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[A fully connected tanh network with zero output weights]] and [[Two nonorthogonal examples with opposite labels and an orthogonal test input]]. Partition the $m$ units into nonempty groups indexed by $j=0,1,\ldots,k,\star$, with $k\ge1$. Write $r_j$ for the fraction in group $j$.

Fix pairwise distinct $0<\beta_j<1$. In group $j$ let the two activations at initialization be $\beta_j+\omega_j$ and $\beta_j-\omega_j$ respectively. Require $\omega_\star=0$ and $\max_j|\omega_j|<\zeta$, where $0<\zeta<\min_j\{\beta_j,1-\beta_j\}$. Equivalently, the first two hidden coordinates at initialization are

$$w^{(1)}=\operatorname{arctanh}(\beta_j+\omega_j)+\operatorname{arctanh}(\beta_j-\omega_j),$$
$$w^{(2)}=\tfrac12\big(\operatorname{arctanh}(\beta_j+\omega_j)-\operatorname{arctanh}(\beta_j-\omega_j)\big).$$

The third coordinates can be chosen separately for each unit in $[-1,1]$. All weights remain trainable. The groups constrain only the initialization.

> [!notation]
> - $r_j$, $\beta_j$, $\omega_j$, $\zeta$ — group fraction, initial mean activation, initial half-difference of activations and radius for the half-differences.
> - $\operatorname{arctanh}$ — inverse hyperbolic tangent.

## Remarks

At $\omega_j=0$ for every group, the training residual is orthogonal to each initial activation vector. With zero output weights this is a stationary point of squared-error gradient flow. If the half-differences are small, a group can take a long time to begin contributing. The third coordinate affects predictions on the test input and never changes during this training.
