---
type: result
summary: For a homogeneous network under gradient flow at a fixed parameter norm, the norm and an output temperature change the path of the direction only through one number, the logit scale, and time runs in units of the squared norm.
rigor: proved
kind: proposition
assumes: ["[[Gradient flow on a sphere of fixed parameter norm]]", "[[Homogeneous network]]", "[[Twice continuously differentiable network output]]", "[[Loss twice continuously differentiable in the prediction]]", "[[No explicit regularization]]"]
independent-of: [data, target, initialization, regime]
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Grokking]]"]
review: draft
---

Let the network be [[Homogeneous network|homogeneous]] of order $L$, with outputs $f(x;\theta)\in\mathbb{R}^C$ that are twice continuously differentiable in $\theta$ away from the origin. Here $L$ is the order and not the number of layers: a two-layer network with a quadratic activation has order 3. Divide its outputs by a fixed temperature $\tau>0$ before a loss $\ell$ that is twice continuously differentiable in the scores, and train it by [[Gradient flow on a sphere of fixed parameter norm|gradient flow at the fixed norm]] $r$ on

$$\mathcal{L}(\theta) = \frac1n\sum_{i=1}^n \ell\bigl(f(x_i;\theta)/\tau,\, y_i\bigr),$$

from the direction $u_0=\theta_0/r$. Write $\kappa = r^L/\tau$ for the **logit scale**. Then the direction $u_t=\theta_t/r$ is

$$u_t = v^{(\kappa)}_{t/r^2},$$

where $v^{(\kappa)}$ starts from $u_0$ and depends on $r$ and $\tau$ only through $\kappa$. Let $T(r,\tau)$ be the first time at which the network classifies at least a given share of a fixed set of examples correctly, infinite if there is no such time. Then

$$T(r,\tau) = r^2\, T\bigl(1,\, 1/\kappa\bigr) .$$

Two runs from one direction with the same logit scale pass through the same directions, and their times are in the ratio of the squared norms.

> [!notation]
> - $C$ — the number of outputs of the network, one for each class.
> - $\tau$ — the temperature: a fixed positive number that divides the outputs before the loss.
> - $\kappa$ — the logit scale: the order-$L$ power of the norm divided by the temperature.
> - $u_t$ — the direction of the parameters at time $t$, a unit vector.
> - $v^{(\kappa)}$ — the path of the direction at the norm one and the temperature $1/\kappa$, from the same start.
> - $T(r,\tau)$ — the infimum of the times at which the accuracy is at least the given share, at the norm $r$ and the temperature $\tau$.

## Proof

For $v\ne0$ let

$$\Lambda_\kappa(v) = \frac1n\sum_{i=1}^n \ell\bigl(\kappa f(x_i;v),\, y_i\bigr).$$

Homogeneity gives $f(x;rv)/\tau = \kappa f(x;v)$, so $\mathcal{L}(rv)=\Lambda_\kappa(v)$ for every $v\ne0$. Differentiating both sides in $v$ gives $\nabla_\theta\mathcal{L}(rv) = r^{-1}\nabla\Lambda_\kappa(v)$. The projection onto the tangent space of the sphere is the same at $\theta=ru$ and at $u$. Hence

$$\frac{\mathrm{d}u_t}{\mathrm{d}t} = \frac1r\frac{\mathrm{d}\theta_t}{\mathrm{d}t} = -\frac{1}{r^2}\left(I_p-u_tu_t^\top\right)\nabla\Lambda_\kappa(u_t) .$$

Let $v^{(\kappa)}$ solve $\mathrm{d}v_q/\mathrm{d}q = -(I_p-v_qv_q^\top)\nabla\Lambda_\kappa(v_q)$ with $v_0=u_0$. The right-hand side is continuously differentiable near the unit sphere and tangent to it, and the sphere is compact, so the solution exists for all times and is unique. The path $t\mapsto v^{(\kappa)}_{t/r^2}$ solves the equation of $u_t$ from the same start, so the two are equal. With $r=1$ and $\tau=1/\kappa$ the same equation gives $u_t=v^{(\kappa)}_t$.

The class that the network predicts is the largest entry of $f(x;ru)=r^Lf(x;u)$, and which entries are largest, ties included, depends on $u$ alone. So the accuracy at time $t$ is that of the direction $v^{(\kappa)}_{t/r^2}$, and the first time at which it is at least the given share is $r^2$ times the same time at the norm one and the temperature $1/\kappa$. ∎

> [!notation]
> - $\Lambda_\kappa$ — the training objective as a function of the direction, at the logit scale $\kappa$.
> - $q$ — the time of the flow at the norm one.

## Remarks

- **How much is new.** The proof is a change of variables, and both halves of it are known. For a homogeneous model, multiplying the initial parameters by a factor is the same as multiplying the output by a power of that factor ([[chizat2019lazy]], Section 1.2). For a loss that does not depend on the norm, a gradient step at the norm $r$ turns the direction as a step at the norm one does with the learning rate divided by $r^2$ ([[vanlaarhoven2017l2]], Section 3.1). What is added is the two together at a held norm, stated for the time to a given accuracy. The same proof works for plain gradient flow, with $r$ the norm at the start. At a held norm $\kappa$ is the logit scale at all times and not only at the start.
- **A scaling that does not hold here.** Near the linearization of a network, and for a given start of the scaled outputs, the temperature enters through $\eta/\tau^2$ alone ([[agarwala2020temperature]], Section 2.2). At a held norm the temperature also changes $\kappa$, and with it the path.
- **Relation to what is measured.** [[At a fixed weight norm an output temperature moves the grokking delay as far as the norm does under cross-entropy]]. The logit scale of that experiment is the mean size of the logits, measured when the network generalizes; here it is a number that is known beforehand. That network has biases and a GELU activation and is trained with AdamW, so the proposition does not explain it as it stands.
- It holds for every smooth loss of the scores. It says that the delay is $r^2$ times a function of the logit scale, and not which function. Under the cross-entropy loss, [[At a fixed norm the time to reach a margin is at least exponential in the logit scale]] adds that.
- Networks with ReLU units are not covered, because the flow need not be unique.
- With a penalty on the squared norm of the parameters in the objective, the statement stays true: its gradient is along the parameters and is removed.
