---
type: result
summary: For gradient descent on a twice differentiable loss bounded below, the effective curvature along the steps telescopes to the loss change, so its largest value approaches two over the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[litman2026origin]]"
locator: "Theorem 4.1"
about: ["[[Edge of stability]]"]
explains: ["[[Edge of stability]]"]
assumes: ["[[The training objective is twice continuously differentiable]]", "[[Objective bounded below by its smallest value]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let $\mathcal{L}\colon\mathbb{R}^p\to\mathbb{R}$ be twice continuously differentiable ([[The training objective is twice continuously differentiable]]) and bounded below by its infimum $\mathcal{L}_{\inf}>-\infty$ ([[Objective bounded below by its smallest value]]). Let $\theta_t$ be the iterates of [[Gradient descent (definition)|gradient descent]] with step size $\eta>0$, and write $\Delta_t=\theta_{t+1}-\theta_t$ for the displacement of one step. Define the triangularly weighted Hessian average along the step segment and the effective curvature along the step,

$$\tilde H_t=2\int_0^1(1-\nu)\,\nabla_\theta^2\mathcal{L}(\theta_t+\nu\Delta_t)\,\mathrm{d}\nu,\qquad \tilde r_t=\frac{\Delta_t^\top\tilde H_t\Delta_t}{\lVert\Delta_t\rVert^2},$$

and let $\mathcal{E}_T=\sum_{t=0}^{T-1}\lVert\Delta_t\rVert^2$ be the accumulated squared step norms. Then for every $T\ge 1$,

$$\sum_{t=0}^{T-1}\lVert\Delta_t\rVert^2\left(\frac{2}{\eta}-\tilde r_t\right)=2\bigl(\mathcal{L}(\theta_0)-\mathcal{L}(\theta_T)\bigr),$$

and therefore

$$\max_{0\le t<T}\tilde r_t\;\ge\;\frac{2}{\eta}-\frac{2\bigl(\mathcal{L}(\theta_0)-\mathcal{L}_{\inf}\bigr)}{\mathcal{E}_T}.$$

> [!notation]
> - $\Delta_t$ — the displacement of one gradient descent step, $\Delta_t=\theta_{t+1}-\theta_t$.
> - $\nu$ — the position along the step segment, from $0$ at $\theta_t$ to $1$ at $\theta_{t+1}$.
> - $\tilde H_t$ — the triangularly weighted average of the Hessian along the step segment.
> - $\tilde r_t$ — the effective curvature of the objective along the step: the Rayleigh quotient of $\tilde H_t$ at $\Delta_t$.
> - $T$ — the number of steps in the prefix that the sum runs over.
> - $\mathcal{E}_T$ — the accumulated squared step norms over the first $T$ steps.
> - $\mathcal{L}_{\inf}$ — the infimum of the objective over the parameter space.

```quote
Let $L:\mathbb{R}^{d}\to\mathbb{R}$ be $C^{2}$ and bounded below by
$L_{\inf}\triangleq\inf_{w}L(w)>-\infty$.
Run gradient descent $w_{k+1}=w_{k}-\eta\nabla L(w_{k})$ with step size $\eta>0$.
[...]
For every $K\geq 1$, the $\|d_{k}\|^{2}$-weighted deviations from $2/\eta$ telescope to the total loss change:

$\displaystyle\sum_{k=0}^{K-1}\|d_{k}\|_{2}^{2}\!\left(\frac{2}{\eta}-\widetilde{r}_{k}\right)=2\bigl(L(w_{0})-L(w_{K})\bigr).$

[...]
Since the left-hand side is bounded above by $\max_{k<K}\widetilde{r}_{k}$ and below by $\min_{k<K}\widetilde{r}_{k}$, we obtain a lower bound on the maximum curvature encountered along the trajectory:

$\displaystyle\max_{0\leq k\leq K-1}\widetilde{r}_{k}\;\geq\;\frac{2}{\eta}-\frac{2\bigl(L(w_{0})-L_{\inf}\bigr)}{E_{K}}.$
```

## Proof

The source telescopes the one-step loss-change formula, which is a second-order Taylor expansion of the objective along each step with the integral remainder. The weighted sum of the deviations is exactly twice the total loss change; dividing by $\mathcal{E}_T$ and bounding the weighted average by the maximum gives the lower bound. The source proves it in Appendix A.

## Remarks

- The source writes the objective as `L`, the parameters as `w_k`, the step displacement as `d_k`, the effective curvature as `\widetilde{r}_k` and the accumulated squared step norms as `E_K`; the wiki writes $\mathcal{L}$, $\theta_t$, $\Delta_t$, $\tilde r_t$ and $\mathcal{E}_T$, since $L$ is the depth and $d$ the input dimension.
- The theorem is about the directional curvature along the steps, not directly about the sharpness $\lambda_{\max}(H)$. The source localizes the same bound to the largest Hessian eigenvalue at an interior point of each step segment in Theorem 4.3.
- The bound holds for every step size and every number of steps; it needs no condition on the data, the model or the initialization, and it does not say that the trajectory converges.
