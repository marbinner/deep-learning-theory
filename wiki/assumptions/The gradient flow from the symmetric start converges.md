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
- **When it can fail.** With cross-entropy, no weight decay and data that the network can separate with an ever larger margin, the loss does not attain its infimum of zero. A flow along which the loss tends to zero then has no limit, and its weights grow without bound. The flow from a symmetric start can converge even then, to a critical point in the symmetric set at which the loss is not zero.
- With an $\ell_2$ penalty and a loss that is bounded below, such as cross-entropy or the squared loss, the flow is bounded, because the penalized objective does not increase along it. This alone does not make it converge.
