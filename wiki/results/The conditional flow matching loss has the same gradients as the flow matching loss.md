---
type: result
summary: Under positivity of the marginal density, the conditional flow matching objective and the flow matching objective differ by a constant that does not depend on the parameters, so their gradients with respect to the parameters are equal.
rigor: proved
kind: theorem
provenance: published
source: "[[lipman2022flow]]"
locator: "Theorem 2"
about: ["[[Flow matching]]"]
assumes: ["[[Positive marginal density along the probability path]]"]
independent-of: [data, target, initialization, algorithm, regime]
review: draft
---

Let $p_t$ be the marginal probability path with marginal vector field $u_t$, and let $v_t$ be the model, a vector field with parameters $\theta$. The Flow Matching objective regresses the model onto the marginal vector field:

$$\mathcal{L}_{\mathrm{FM}}(\theta) = \mathbb{E}_{t, p_t(x)} \lVert v_t(x) - u_t(x) \rVert^2,$$

with $t$ uniform on $[0,1]$ and $x \sim p_t$. The Conditional Flow Matching objective regresses it onto the conditional vector field instead:

$$\mathcal{L}_{\mathrm{CFM}}(\theta) = \mathbb{E}_{t, q(x_1), p_t(x \mid x_1)} \lVert v_t(x) - u_t(x \mid x_1) \rVert^2,$$

with $x_1 \sim q$ and $x \sim p_t(x \mid x_1)$. Both are intractable to compute exactly, but the second needs only samples of the conditional path and the conditional vector field. Suppose the marginal density is positive at every point and time, as in [[Positive marginal density along the probability path]]. Then, up to a constant that does not depend on $\theta$, the two objectives are equal:

$$\nabla_\theta \mathcal{L}_{\mathrm{FM}}(\theta) = \nabla_\theta \mathcal{L}_{\mathrm{CFM}}(\theta).$$

Training by the conditional objective therefore optimizes the marginal one in expectation, without ever computing the marginal vector field.

```quote
Assuming that $p_{t}(x)>0$ for all $x\in\mathbb{R}^{d}$ and $t\in[0,1]$, then, up to a constant independent of $\theta$, ${\mathcal{L}}_{\scriptscriptstyle\text{CFM}}$ and ${\mathcal{L}}_{\scriptscriptstyle\text{FM}}$ are equal. Hence, $\nabla_{\theta}\mathcal{L}_{\scriptscriptstyle\text{FM}}(\theta)=\nabla_{\theta}\mathcal{L}_{\scriptscriptstyle\text{CFM}}(\theta)$.
```

> [!notation]
> - $u$ — the vector field of a flow, as a function of time and of the point; $u_t(x \mid x_1)$ is a conditional vector field.
> - $q$ — the distribution that the conditional paths are mixed over: the data sample $x_1$, or, with a pair of endpoints, the coupling of the source and target points.
> - $v$ — the velocity field of the flow, the object the method regresses onto or that the interpolant has.

## Proof

The source proves it in Appendix A: expanding both squares and comparing the expectations term by term, the cross terms agree because the marginal vector field is the conditional one averaged over the conditional path weighted by its marginal (the aggregation of Eq. (8) of the source), and the quadratic terms agree up to a constant in $x_1$ and $\theta$; the positivity of the marginal density makes the weighting well defined.

## Remarks

- The equivalence is between the objectives as expectations, not between finite batches: the source says the conditional objective "allows us to easily sample unbiased estimates" of the gradient of the marginal one, as long as the conditional path can be sampled and its conditional vector field computed (Section 3.2). Tong et al. study the variance of the regression target and show that averaging the target over a batch of pairs drives it to zero, which their optimal-transport coupling already reduces (Appendix C.1 and D.1).
- Tong et al. state the same theorem for a general conditioning variable, as their Theorem 3.2, under the same positivity of the marginal density; the statement above is the special case of one data sample per conditional path.
- The theorem says the two objectives have the same gradients, not that the trained model is the same: the minimizers agree only up to the constant, and the statement says nothing about the optimization error of either.