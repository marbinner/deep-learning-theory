---
type: result
summary: For full-batch gradient descent whose loss meets the source's assumptions, the predicted dynamics track the loss, the sharpness and the deviation from the constrained trajectory up to higher order terms.
rigor: proved
kind: theorem
provenance: published
source: "[[damian2023self]]"
locator: "Theorem 1"
about: ["[[Edge of stability]]", "[[Self-stabilization]]"]
assumes: ["[[Gradient descent (definition)]]", "[[No explicit regularization]]", "[[Progressive sharpening along the constrained trajectory]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[The predicted dynamics of the edge of stability form a two-dimensional system]]"]
explains: ["[[Edge of stability]]"]
shows: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ be the training loss, $\eta$ the step size, and let $\theta_t$ be the iterates of full-batch [[Gradient descent (definition)|gradient descent]], with no explicit regularization ([[No explicit regularization]]). Let $\theta^\dagger_t$ be the iterates of projected gradient descent on the stable set, where [[Progressive sharpening along the constrained trajectory]] holds, and let $u_t$ be the unit top Hessian eigenvector there. Write $\nabla_\theta\lambda_{\max}(H)_t$ for the gradient of the sharpness at $\theta^\dagger_t$ and $\nabla_\theta\lambda_{\max}(H)_t^\perp$ for its component orthogonal to $u_t$. The source defines the small quantity $\varepsilon_t=\eta\sqrt{\alpha_t}$ and $\varepsilon=\sup_t\varepsilon_t$, where $\alpha_t$ is the progressive sharpening force at $\theta^\dagger_t$, and the constants $\rho_3$ bounding the operator norm of $\nabla_\theta^3\mathcal{L}$ and $\rho_4$ the Lipschitz constant of $\nabla_\theta^3\mathcal{L}$. Let $\hat v_t$ be the predicted dynamics of [[The predicted dynamics of the edge of stability form a two-dimensional system]], with $\hat x_t=u_t\cdot\hat v_t$ and $\hat y_t=\nabla_\theta\lambda_{\max}(H)_t^\perp\cdot\hat v_t$.

Assume that the loss is three times continuously differentiable, that at every iterate of the constrained trajectory the second-largest Hessian eigenvalue is below $c/\eta$ for some absolute constant $c<2$, that $\rho_4=O(\eta\rho_3^2)$, that the progressive sharpening force and the stabilization force are of constant order relative to each other and that the stabilization force is of order $\rho_3$, and that the ratios of $\lVert\nabla_\theta^3\mathcal{L}_t\rVert$, of $\lvert\nabla_\theta^2\mathcal{L}_t\rvert$ along the component of $\hat v_t$ orthogonal to $u_t$, and of $\lvert\lambda_{\min}(\nabla_\theta^2\mathcal{L}_t)\rvert$ to the corresponding operator norms are each at most $O(\varepsilon)$ for every pair of directions orthogonal to $u_t$. Let $\mathscr{T}=O(\varepsilon^{-1})$ and suppose that $\min_{t\le\mathscr{T}}|\hat x_t|\ge c_1\delta$ for a constant $c_1$. Then for every $t\le\mathscr{T}$,

$$\mathcal{L}(\theta_t)=\mathcal{L}(\theta^\dagger_t)+\hat x_t^2/\eta+O(\varepsilon\delta^2/\eta),$$

$$\lambda_{\max}\bigl(H(\theta_t)\bigr)=2/\eta+\hat y_t+(\nabla_\theta\lambda_{\max}(H)_t\cdot u_t)\,\hat x_t+O(\varepsilon^2/\eta),$$

$$\theta_t=\theta^\dagger_t+\hat v_t+O(\varepsilon\delta),$$

where $\delta$ is the deviation scale of [[The sharpness of the simplified dynamics has a conserved quantity and bounded fluctuations]].

> [!notation]
> - $\varepsilon$ — the small quantity that controls the Taylor expansion errors, $\varepsilon=\sup_t\varepsilon_t$ with $\varepsilon_t=\eta\sqrt{\alpha_t}$.
> - $\rho_3$ — a bound on the operator norm of the third derivative of the loss.
> - $\rho_4$ — the Lipschitz constant of the third derivative of the loss.
> - $\mathscr{T}$ — the time horizon $O(\varepsilon^{-1})$ of the theorem.
> - $c$ — the absolute constant below which the second-largest Hessian eigenvalue lies, $c<2$.
> - $c_1$ — the constant of the lower bound on $|\hat x_t|$ within the horizon.

```quote
Let $\mathscr{T}:=O(\epsilon^{-1})$ and assume that $\min_{t\leq\mathscr{T}}\absolutevalue{\xs_t}\geq c_{1}\delta.$ Then for any $t\leq\mathscr{T}$, we have [...] Theorem 1 says that up to higher order terms, the predicted dynamics $\accentset{\star}{v}_{t}$ capture the deviation from the constrained trajectory and allow us to predict the sharpness and loss of the current iterate. In particular, the GD trajectory $\{\theta_{t}\}_{t}$ should be though of as following the constrained PGD trajectory $\{\theta^{\dagger}\}_{t}$ plus a rapidly oscillating process whose dynamics are given by the predicted dynamics eq. 6.
```

## Proof

The source proves the theorem in Sections 5 and Appendix C. It Taylor-expands the gradient around each iterate of the constrained trajectory, defines the predicted dynamics $\hat v_t$ by a recursion (Appendix C, equation 6), and shows by induction that the true deviation $\theta_t-\theta^\dagger_t$ stays within $O(\varepsilon\delta)$ of $\hat v_t$ for $t\le\mathscr{T}$; the loss and sharpness identities then follow from Taylor expansions of $\mathcal{L}$ and of the sharpness around $\theta^\dagger_t$.

## Remarks

- The source writes the sharpness as `S(\theta)`, the loss as `L`, the predicted displacement as `\accentset{\star}{v}_{t}` and its components as `\accentset{\star}{x}_{t}`, `\accentset{\star}{y}_{t}`; the wiki writes the sharpness $\lambda_{\max}(H)$, the loss $\mathcal{L}$ and the predicted deviation $\hat v_t$. The source's orders $\Theta(1)$ and $\Theta(\rho_3)$ are written here in words, since the wiki does not use $\Theta$ for an order of growth.
- The theorem is local: it couples the true and the constrained trajectories for $O(\varepsilon^{-1})$ steps and does not prove convergence to a stationary point of the constrained problem (Section 8.1 of the source).
- The assumptions of the source's Assumptions 3 to 5 are verified numerically by the source in Appendix E for an MLP, a CNN, a ResNet18 and a transformer, and the second eigenvalue is held below $1.9/\eta$ in its experiments; the proof assumes them rather than deriving them.
