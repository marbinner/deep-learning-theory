---
type: result
summary: In the two-parameter second-order regression model with one small negative and one positive eigenvalue, gradient descent sharpens until the largest NTK eigenvalue stays just below two over the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[agarwala2022second]]"
locator: "Theorem 2.1"
assumes: ["[[Second-order regression model (definition)]]", "[[Gradient descent (definition)]]", "[[Infinite training time]]"]
independent-of: ["data", "target"]
shows: ["[[Edge of stability]]"]
models: ["[[Quadratic models of training]]"]
about: ["[[Mechanism of the edge of stability]]"]
review: draft
---

Let the objective be the [[Second-order regression model (definition)|second-order regression model]] with one output, $z(\theta)=\frac{1}{2}\left(\theta^\top Q\theta-E\right)$ and $\mathcal{L}=z^2/2$, with $Q$ a symmetric $2\times2$ matrix, $E=0$, and eigenvalues $-\varepsilon$ and $1$ for some $0<\varepsilon\le\kappa$. Run [[Gradient descent (definition)|gradient descent]] with step size $\eta$, and let $\lambda_{\max}$ be the largest eigenvalue of $J_tJ_t^\top$, where $J_t=\partial z/\partial\theta$ at $\theta_t$. Then there is a neighbourhood $U$ of parameters and an interval $[\eta_1,\eta_2]$ of step sizes such that for every $\theta_0\in U$ and every $\eta\in[\eta_1,\eta_2]$,

$$2/\eta-\delta_\lambda\le\lim_{t\to\infty}\lambda_{\max}\le 2/\eta,$$

with $\delta_\lambda=O(\varepsilon)$.

```quote
There exists an $\epsilon_{c}>0$ such that for a quadratic regression model with $E=0$ and eigenvalues $\{-\epsilon,1\}$, $\epsilon\leq\epsilon_{c}$. there exists a neighborhood $U\subset\mathbb{R}^{2}$ and interval $[\eta_{1},\eta_{2}]$ such that for initial $\bm{\theta}\in U$ and learning rate $\eta\in[\eta_{1},\eta_{2}]$, the model displays edge-of-stability behavior:
```

> [!notation]
> - $\varepsilon$ — the magnitude of the negative eigenvalue of $Q$.
> - $\kappa$ — the threshold on $\varepsilon$ below which the theorem holds.
> - $J_t$ — the Jacobian $\partial z/\partial\theta$ at $\theta_t$.
> - $T_t(0)$ — the rescaled squared norm of the Jacobian at step $t$, $T_t(0)=\eta\lVert J_t\rVert^2$, the curvature of the model.
> - $U$ — the neighbourhood of initial parameters in which the theorem holds.
> - $\delta_\lambda$ — the gap between $2/\eta$ and the limiting largest eigenvalue.

## Proof

In the source, Appendix B.4, from the two-step dynamics of the model: the dynamics are written in the distance from the nullcline of the residual, the higher-order terms are bounded in Lemma B.2, and the reduced dynamics of Theorem B.3 give that the distance tends to $-\varepsilon/2+O(\varepsilon^2)$ and the residual to zero. Since the rescaled curvature $T(0)=\eta\lambda_{\max}$ differs from $2$ by that distance to first order, the limit lies within $O(\varepsilon/\eta)$ of $2/\eta$.

## Remarks

- The source writes the eigenvalue as `ϵ` and the gap as `δ_λ`; this page writes $\varepsilon$ for the magnitude of the negative eigenvalue, as the wiki's notation asks.
- The theorem is stated for the two-parameter model and for a neighbourhood of initializations and a band of step sizes whose existence it proves; the source does not give them in closed form.
- The source reports that in higher dimensions the model shows the same behaviour generically, with a phase diagram of the final $\lambda_{\max}$ against the initialization variances (Section 3.3, Figure 4); that is a numerical observation, not part of this theorem.
- The edge of stability here is the one of the largest NTK eigenvalue. The source notes that for a twice-differentiable model trained with the squared loss this equals the largest Hessian eigenvalue as the model converges to a stationary point (Section 2.2).
- On [[Mechanism of the edge of stability]]: this theorem proves both halves of that problem's mechanism together — the sharpening to the threshold and the sharpness ending within $O(\varepsilon)$ below $2/\eta$ — in the two-parameter model, the "model that is not a practical network" whose existence the problem allows a partial result to take.
