---
type: result
summary: For the simplified dynamics of the displacement along the top eigenvector and of the change in sharpness, the quantity h(beta xi^2 / (2 alpha)) + psi^2 / alpha is conserved, and the fluctuations of xi and psi are bounded.
rigor: proved
kind: corollary
provenance: published
source: "[[damian2023self]]"
locator: "Lemma 3 and Corollary 1"
about: ["[[Self-stabilization]]", "[[Mechanism of the edge of stability]]"]
assumes: ["[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture]
shows: ["[[Edge of stability]]"]
review: draft
---

Let $\mathcal{L}$ be the training loss, $\eta$ the step size, and let $\theta_t$ be the iterates of full-batch [[Gradient descent (definition)|gradient descent]]. Fix a reference point $\theta^\star$ on the constrained trajectory and write $\alpha$ for the progressive sharpening force $-\nabla_\theta\mathcal{L}\cdot\nabla_\theta\lambda_{\max}(H)$ at $\theta^\star$ and $\beta$ for the stabilization force $\lVert\nabla_\theta\lambda_{\max}(H)\rVert^2$ there, with $\alpha>0$. The simplified dynamics are the source's, under the assumptions it states for Section 4: that the gradient of the sharpness is orthogonal to the top Hessian eigenvector, that the gradients of the loss and of the sharpness lie in the kernel of the Hessian of the loss, and that higher-order error terms are ignored. Let $\xi(t)$ be the envelope of the displacement along the top Hessian eigenvector and $\psi(t)$ the envelope of the change in sharpness, which follow the simplified dynamics

$$\xi'(t)=\xi(t)\,\psi(t),\qquad \psi'(t)=\alpha-\beta\,\frac{\xi(t)^2}{2},$$

where the prime is $\mathrm{d}/\mathrm{d}t$. Then the quantity

$$g\bigl(\xi(t),\psi(t)\bigr)=h\!\left(\frac{\beta\,\xi(t)^2}{2\alpha}\right)+\frac{\psi(t)^2}{\alpha},\qquad h(z)=z-\log z-1,$$

is conserved along the dynamics, and the system has the unique fixed point $(\xi,\psi)=(\delta,0)$ with the deviation scale $\delta=\sqrt{2\alpha/\beta}$. The conserved quantity bounds the trajectory: for all $t$,

$$\xi(0)\le \xi(t)\lesssim \delta\sqrt{\log\bigl(\delta/\xi(0)\bigr)},\qquad |\psi(t)|\lesssim \sqrt{\alpha\log\bigl(\delta/\xi(0)\bigr)}.$$

The fluctuations in the sharpness are $\tilde O(\sqrt{\alpha})$ and those in the unstable direction are $\tilde O(\delta)$.

> [!notation]
> - $\alpha$ — the progressive sharpening force at a constrained iterate, $-\nabla_\theta\mathcal{L}\cdot\nabla_\theta\lambda_{\max}(H)$; a constant evaluated at the reference point in the simplified dynamics, and time-varying along the constrained trajectory in the general dynamics.
> - $\beta$ — the stabilization force at a constrained iterate, $\lVert\nabla_\theta\lambda_{\max}(H)\rVert^2$; a constant in the simplified dynamics.
> - $\delta$ — the deviation scale at a constrained iterate, $\sqrt{2\alpha/\beta}$.
> - $\xi$ — the envelope of the displacement along the top Hessian eigenvector in the simplified dynamics.
> - $\psi$ — the envelope of the change in sharpness in the simplified dynamics.
> - $s$ — a time index, running over the iterates of the constrained trajectory in the sums of the generalized dynamics of Section 5.
> - $g$ — the conserved quantity of the simplified dynamics.
> - $h$ — the function $h(z)=z-\log z-1$ of the conserved quantity.
> - $z$ — the argument of $h$.

```quote
Let $h(z):=z-\log z-1$. Then the quantity $\displaystyle g(X(t),Y(t)):=h\quantity(\frac{\beta X(t)^2}{2\alpha})+\frac{Y(t)^{2}}{\alpha}$ is conserved. [...] As a result we can use the conservation of $g$ to explicitly bound the size of the trajectory: [...] For all $t$, $X(0)\leq X(t)\lesssim\delta\sqrt{\log(\delta/X(0))}$ and $\absolutevalue{Y(t)}\lesssim\sqrt{\alpha\log(\delta/X(0))}$. The fluctuations in sharpness are $\tilde{O}(\sqrt{\alpha})$, while the fluctuations in the unstable direction are $\tilde{O}(\delta)$.
```

## Proof

The source proves Lemma 3 by differentiating $g$ along the dynamics: the two terms of the derivative cancel, $\frac{\mathrm{d}}{\mathrm{d}t}g=\frac{\beta\xi^2\psi}{\alpha}-2\psi+\frac{2}{\alpha}\psi\bigl[\alpha-\beta\xi^2/2\bigr]=0$. Corollary 1 follows by solving $g(\xi(t),\psi(t))=g(\xi(0),\psi(0))$ for $\xi(t)$ and $\psi(t)$: since $h(z)\ge 0$ with equality only at $z=1$, the conservation forces $\xi(t)\ge\xi(0)$ and bounds $\xi(t)$ and $|\psi(t)|$ logarithmically in $\delta/\xi(0)$.

## Remarks

- The source writes the sharpness as `S(\theta)`, the loss as `L`, the displacement and sharpness envelopes as `X(t)` and `Y(t)`; the wiki writes the sharpness $\lambda_{\max}(H)$, the loss $\mathcal{L}$ and the envelopes $\xi(t)$ and $\psi(t)$.
- The source calls the system a Lotka-Volterra predator-prey model after a change of variables, and a classical example of a negative feedback loop: the conserved quantity is the level curve of the predator-prey invariant.
- The bound holds for the simplified dynamics of Section 4, where $\alpha$ and $\beta$ are constants evaluated at the reference point $\theta^\star$, $\nabla_\theta\lambda_{\max}(H)$ is constant, and the Section-4 assumptions of the statement hold; the generalized dynamics of Section 5 make the coefficients time-dependent — $\alpha_t$ and $\beta_{s\to t}$ in its two-dimensional system (see [[The predicted dynamics of the edge of stability form a two-dimensional system]]).
- On [[Mechanism of the edge of stability]]: the problem's second statement asks that the sharpness stay in a band around $2/\eta$ and asks what the band's width is; this corollary bounds the fluctuations of the simplified dynamics by $\tilde O(\sqrt{\alpha})$ in the sharpness and $\tilde O(\delta)$ in the unstable direction, which is that band's width in the simplified setting.
