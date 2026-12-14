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

```quote
Assumption 4.2. For any $x\in\Gamma$, $\nabla^{2}L(x)$ has a positive eigengap, i.e., $\lambda_{1}(\nabla^{2}L(x))>\lambda_{2}(\nabla^{2}L(x))$.

[...] We also make the following assumption to ensure that $\lambda_{1}(\nabla^{2}L(\cdot))$ is differentiable, which is necessary for our main results, Theorems 4.4 and 4.6.

[...] Note Equation 5 is not guaranteed to have a global solution, i.e., a well-defined solution for all $\tau\geq 0$, for the following two reasons: (1). when the multiplicity of top eigenvalue is larger than $1$, $\lambda_{1}(\nabla^{2}L(\cdot))$ may be not differentiable and (2). the projection matrix is only defined on $\Gamma$ and the equation becomes undefined when the solution leaves $\Gamma$, i.e., moving across the boundary of $\Gamma$. For simplicity, we make Assumption 4.2 that every point on $\Gamma$ has a positive eigengap.
```

> [!notation]
> - $\Gamma$ — the manifold of local minimizers of the loss.
> - $\lambda_2(H)$ — the second largest eigenvalue of the Hessian $H$.

## Remarks

- The assumption makes the largest eigenvalue differentiable on $\Gamma$, which the source needs for its limiting flow.
- The source also considers the smaller manifold on which the gap holds, so the assumption can be read as restricting attention to that part of $\Gamma$.
