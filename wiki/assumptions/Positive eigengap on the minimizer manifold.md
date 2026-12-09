---
type: assumption
summary: At every point of the manifold of minimizers, the largest Hessian eigenvalue is strictly larger than the second largest.
axis: objective
source: "[[arora2022understanding]]"
locator: "Assumption 4.2"
about: ["[[Edge of stability]]"]
review: draft
---

For every $\theta\in\Gamma$,

$$\lambda_{\max}\bigl(H(\theta)\bigr)>\lambda_2\bigl(H(\theta)\bigr),$$

where $\lambda_2(H)$ is the second largest eigenvalue of $H$.

> [!notation]
> - $\Gamma$ — the manifold of local minimizers of the loss.
> - $\lambda_2(H)$ — the second largest eigenvalue of the Hessian $H$.

## Remarks

- The assumption makes the largest eigenvalue differentiable on $\Gamma$, which the source needs for its limiting flow.
- The source also considers the smaller manifold on which the gap holds, so the assumption can be read as restricting attention to that part of $\Gamma$.
