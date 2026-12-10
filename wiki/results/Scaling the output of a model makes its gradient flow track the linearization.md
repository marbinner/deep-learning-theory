---
type: result
summary: For any smooth model trained by gradient flow on an objective whose output is scaled by a factor alpha, a large alpha keeps the parameters near their initialization and the model near its linearization on any finite horizon.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2019lazy]]"
locator: "Theorem 2.2"
assumes: ["[[Large output scale]]", "[[Gradient flow (definition)]]"]
review: draft
---

Let $h$ be a model with parameters $\theta \in \mathbb{R}^p$, trained through the objective $G_\alpha(\theta) = \frac{1}{\alpha^2} \Phi(\alpha h(\theta))$ by [[Gradient flow (definition)|gradient flow]] from an initialization $\theta_0$ with $h(\theta_0) = 0$. Write $\bar h$ for the linearization of $h$ at $\theta_0$, and let $\theta_\alpha(t)$ and $\bar\theta_\alpha(t)$ be the gradient flows of $G_\alpha$ and of the scaled objective of the linearized model from $\theta_0$. Then for every time horizon $T > 0$,

$$\sup_{t \in [0,T]} \lVert \theta_\alpha(t) - \theta_0 \rVert = O(1/\alpha), \qquad \sup_{t \in [0,T]} \lVert \theta_\alpha(t) - \bar\theta_\alpha(t) \rVert = O(1/\alpha^2),$$

$$\sup_{t \in [0,T]} \lVert \alpha h(\theta_\alpha(t)) - \alpha \bar h(\bar\theta_\alpha(t)) \rVert = O(1/\alpha),$$

where the constants do not depend on $\alpha$. Training does not leave the neighbourhood of the linearization: the model stays within $O(1/\alpha)$ of its first-order Taylor expansion at initialization, on any finite horizon and whatever the loss.

> [!notation]
> - $\alpha$ — the scale of the output: the factor by which the output of the model is multiplied before the loss is applied.
> - $h$ — the model: a map from the parameters to the output that the loss is applied to.
> - $\Phi$ — the loss, a function of the output of the model; the source writes `R` for it.
> - $G_\alpha$ — the training objective of the scaled model; the source writes `F_\alpha` for it.
> - $\mathrm{J}$ — the differential of the model with respect to its parameters, written $\mathrm{J}h$; the source writes `Dh` for it.
> - $\bar h$ — the linearization of the model at the initialization.
> - $N$ — a number of steps.
> - $\mathrm{Lip}$ — the Lipschitz constant of the function in brackets.
> - $T$ — the time horizon on which the bounds hold: the time that the gradient flow reaches in $N$ steps of size $1/\mathrm{Lip}(\nabla G_\alpha)$; the source writes `K` for $N$, which in this wiki is a kernel.

```quote
Theorem 2.2 (General lazy training). Assume that $h(w_{0})=0$. Given a fixed time horizon $T>0$, it holds $\sup_{t\in[0,T]}\|w_{\alpha}(t)-w_{0}\|=O(1/\alpha)$,

$\displaystyle\sup_{t\in[0,T]}\|w_{\alpha}(t)-\bar{w}_{\alpha}(t)\|=O(1/\alpha^{2})$

and

$\displaystyle\sup_{t\in[0,T]}\|\alpha h(w_{\alpha}(t))-\alpha\bar{h}(\bar{w}_{\alpha}(t))\|=O(1/\alpha).$
```

## Proof

In the source, Section 2.2 and Appendix B: compare the two gradient flows through the pushforward metric that the model induces on the output space, and bound the difference of their velocities. The constants depend exponentially on the horizon $T$, which the source says can be removed for the square loss, where the next theorem gives a bound polynomial in the number of steps.

## Remarks

- The condition $h(\theta_0) = 0$ removes the bias term of the linearization; the source says this is achieved in practice by symmetrizing the initialization, replicating units with opposite signs (Section 3.1), and that a centred model plays the same role (Section 3.2).
- The bound is on a finite horizon and its constants grow exponentially in $T$; the uniform-in-time version under a strongly convex loss is [[Training a strongly convex loss in the lazy regime converges linearly]].
- The theorem is about any smooth parametric model, not only a wide network: the scale of the output, not the number of parameters, is what the bound needs (Section 1.2).
