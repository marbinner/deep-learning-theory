---
type: assumption
summary: The gradient flow from the unperturbed symmetric start tends to a point as time goes to infinity.
axis: regime
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Symmetries of the loss landscape]]"]
review: draft
---

Let $\bar\theta_0$ be the point of [[Start near a parameter vector that the symmetry leaves fixed]]. The [[Gradient flow (definition)|gradient flow]] $\bar\theta_t$ that starts at $\bar\theta_0$ itself exists for all times, and $\bar\theta_t\to\theta^\star$ as $t\to\infty$ for some $\theta^\star\in\mathbb{R}^p$.

> [!notation]
> - $\bar\theta_t$ — the gradient flow from the point of the symmetric set near which training starts.
> - $\theta^\star$ — the limit of this flow.

## Remarks

- The limit is a critical point of the training objective, and it lies in the symmetric set, because the flow does and the set is closed.
- **When it fails.** Cross-entropy without weight decay on data that the network can separate has no minimum at a finite point, and the weights grow without bound.
- With an $\ell_2$ penalty the flow is bounded. It then converges, for example, if the training objective is real analytic. This is the theorem of Łojasiewicz on gradient flows, recalled here without a source; no statement of this wiki rests on it.
