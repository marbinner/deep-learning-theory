---
type: assumption
summary: The score model can represent the optimal score of the noised empirical distribution, so capacity does not limit what the minimizer of denoising score matching can be.
axis: architecture
source: "[[gu2025memorization]]"
locator: "Section 1 and Appendix A.1"
review: draft
---

The function class of the score model contains the optimal score of the noised empirical distribution at every noise level. The model has enough capacity that the minimizer of the denoising score matching objective is not held back by the approximation class; the objective is still non-convex in the parameters, so this does not say that training reaches the minimizer.

```quote
It is noted that when $\bm{s}_{\theta}(z_{t},t)$ is parameterized using a neural network $\theta$, the objective in equation 5 is typically highly non-convex w.r.t. $\theta$. Therefore, achieving this theoretical optimum necessitates a model $\theta$ with sufficient capacity.
```

## Remarks

- The condition is on the function class, not on a particular width or depth. The source does not give a size at which it holds.
- It is used together with [[Exact minimizer of the training objective]]: capacity says that the optimum is representable, and the exact-minimizer condition says that the fitted score is that optimum.
