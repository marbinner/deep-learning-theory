---
type: result
summary: For full-batch gradient descent whose loss meets the source's assumptions, the predicted dynamics of the deviation from the constrained trajectory have the form of a two-dimensional system with time-dependent coefficients.
rigor: proved
kind: lemma
provenance: published
source: "[[damian2023self]]"
locator: "Lemma 4"
about: ["[[Edge of stability]]", "[[Self-stabilization]]"]
assumes: ["[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[Progressive sharpening along the constrained trajectory]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[The sharpness of the simplified dynamics has a conserved quantity and bounded fluctuations]]"]
review: draft
---

Let $\mathcal{L}$ be the training loss, $\eta$ the step size, and let $\theta_t$ be the iterates of full-batch [[Gradient descent (definition)|gradient descent]], with no explicit regularization ([[No explicit regularization]]). Let $\theta^\dagger_t$ be the iterates of projected gradient descent on the stable set, where [[Progressive sharpening along the constrained trajectory]] holds, and let $u_t$ be the unit top Hessian eigenvector at $\theta^\dagger_t$. Write $\nabla_\theta\lambda_{\max}(H)_t$ for the gradient of the sharpness at $\theta^\dagger_t$ and $\nabla_\theta\lambda_{\max}(H)_t^\perp$ for its component orthogonal to $u_t$. The source defines the predicted dynamics $\hat v_t$ of the deviation from the constrained trajectory by a recursion (its Appendix C) and writes $\hat x_t=u_t\cdot\hat v_t$ and $\hat y_t=\nabla_\theta\lambda_{\max}(H)_t^\perp\cdot\hat v_t$. Then

$$\hat x_{t+1}=-(1+\eta\hat y_t)\,\hat x_t,\qquad \hat y_{t+1}=\eta\sum_{s=0}^{t}\beta_{s\to t}\left[\frac{\delta_s^2-\hat x_s^2}{2}\right],$$

where $\delta_s$ is the deviation scale at the iterate $s$ of the constrained trajectory and $\beta_{s\to t}$ is the time-dependent stabilization force of [[The sharpness of the simplified dynamics has a conserved quantity and bounded fluctuations]], the change in sharpness between times $s$ and $t+1$ after a displacement of $\nabla_\theta\lambda_{\max}(H)_s^\perp$ at time $s$.

> [!notation]
> - $\hat v$ — the deviation from the constrained trajectory that the predicted dynamics give.
> - $\hat x$, $\hat y$ — the components of $\hat v$ along $u_t$ and along the component of the sharpness gradient orthogonal to $u_t$.
> - $u$ — the unit eigenvector of the largest Hessian eigenvalue, when that eigenvalue is unique.
> - $s$ — a time index, running over the iterates of the constrained trajectory in the sums of the predicted dynamics.

```quote
Let $\accentset{\star}{v}_{t}$ denote our predicted dynamics (defined in Appendix C). Letting $\accentset{\star}{x}_{t}=u_{t}\cdot\accentset{\star}{v}_{t}$ and $\accentset{\star}{y}_{t}=\nabla S_{t}^{\perp}\cdot\accentset{\star}{v}_{t}$, we have [...] As we will see in Theorem 1, the $x,y$ directions alone suffice to determine the loss and sharpness values and, in fact, the EOS dynamics can be fully captured by this 2d dynamical system with time-dependent coefficients.
```

## Proof

The source defines the predicted dynamics in Appendix C (its equation 6) and proves Lemma 4 by a third-order Taylor expansion of the gradient around each iterate of the constrained trajectory, tracking all the error terms.

## Remarks

- The source writes the predicted displacement as `\accentset{\star}{v}_{t}` and its components as `\accentset{\star}{x}_{t}`, `\accentset{\star}{y}_{t}`; the wiki writes them $\hat v_t$, $\hat x_t$, $\hat y_t$. The source writes the sharpness as `S(\theta)` and its gradient as `\nabla S_t`; the wiki writes the sharpness $\lambda_{\max}(H)$ and its gradient $\nabla_\theta\lambda_{\max}(H)$.
- The $\hat x_t$ update is the rule for gradient descent on a quadratic with sharpness $2/\eta+\hat y_t$: when the sharpness is above $2/\eta$, $|\hat x_t|$ grows, and the $\hat y_{t+1}$ update carries the self-stabilization force that lowers $\hat y_t$ once $|\hat x_t|$ exceeds $\delta_s$.
- When $\beta_{s\to t}$ is constant, the update reduces to the simplified dynamics of Section 4, which [[The sharpness of the simplified dynamics has a conserved quantity and bounded fluctuations]] analyzes fully.
