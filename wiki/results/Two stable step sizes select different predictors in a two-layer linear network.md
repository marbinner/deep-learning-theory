---
type: result
summary: "In a linear network with one hidden unit, two step sizes can both decrease the training loss to zero and give provably different predictions on an unseen input."
rigor: proved
kind: proposition
assumes: ["[[A single observed coordinate in two dimensions]]", "[[Unequal factors with a positive training residual]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Optimizer-dependent implicit bias]]", "[[Step size and solution selection]]"]
review: draft
---

Consider the [[Deep linear network (definition)|two-layer linear network]] with one hidden unit

$$f(x)=a(u x^{(1)}+v x^{(2)}).$$

Here $x^{(1)},x^{(2)}$ denote the two coordinates of one input. Fit [[A single observed coordinate in two dimensions|the first coordinate example]] by [[Gradient descent (definition)|gradient descent]] on half the squared error, updating all three weights. Start at $a_0=2$, $u_0=v_0=1$.

**Both step sizes $1/10$ and $1/5$ drive the training loss monotonically to zero. The smaller step gives a strictly larger limiting prediction at $(0,1)$.** The two runs start at the same parameters.

More generally, take [[Unequal factors with a positive training residual|unequal positive factors]] with $a_0>u_0$, $a_0u_0>1$ and $v_0=1$. For every $0<\eta\leq 1/(a_0^2+u_0^2)$ the factors converge and their product tends to one. With $r_t=a_tu_t-1$ and $D_t=a_t^2-u_t^2$, the limiting imbalance satisfies

$$1-\frac{\eta r_0^2}{4(1-\eta)}\leq \frac{D_\infty}{D_0}
\leq 1-\eta^2r_0^2.$$

In particular, two allowed step sizes $\eta_1<\eta_2$ give different limiting predictors whenever $\eta_1/(4(1-\eta_1))<\eta_2^2$.

> [!notation]
> - $a$ — scalar output weight.
> - $u$ — input weight on the observed coordinate.
> - $v$ — input weight on the unseen coordinate.
> - $r_t$ — residual on the training example after step $t$.
> - $D_t$ — difference of squared factors, with limit $D_\infty$.

```figure
id: step-size-imbalance-bounds
title: Separating two limiting predictors without running either to convergence
about: The limiting difference of squares divided by its starting value lies between the curves for initial factors two and one. At step size 0.1 the lower bound exceeds 0.97. At 0.2 the upper bound is 0.96. The unseen prediction increases with this difference.
x: step size | 0.001 .. 0.2
y: fraction of initial imbalance retained | 0.93 .. 1.005
series: upper bound | 1-x^2
series: lower bound | 1-x/(4*(1-x))
rule: y = 0.96 | upper bound at 0.2
```

## Proof

The gradient in $v$ vanishes. The remaining updates are

$$a_{t+1}=a_t-\eta u_t r_t,\qquad u_{t+1}=u_t-\eta a_t r_t.$$

If both factors are positive and no larger than their initial values and $r_t\geq0$, both next factors stay positive and do not increase. For example $u_{t+1}=(1-\eta a_t^2)u_t+\eta a_t$. Multiplication gives

$$r_{t+1}=r_t\left[1-\eta(a_t^2+u_t^2)+\eta^2 a_tu_t r_t\right].$$

The bracket is nonnegative by the step size restriction. It is at most $1-2\eta$ because $a_t^2+u_t^2\geq 2(1+r_t)$ and $\eta a_tu_t\leq1/2$. Induction gives $0\leq r_t\leq (1-2\eta)^t r_0$. Thus both factors converge and the limiting product is one.

Subtracting the squared updates gives $D_{t+1}=D_t(1-\eta^2r_t^2)$. Each multiplier lies in $(0,1]$. Keeping just the first gives the upper bound. By induction, a product of numbers in $[0,1]$ is at least one minus the sum of their shortfalls from one. The geometric residual bound gives

$$\sum_{t=0}^\infty \eta^2r_t^2\leq
\frac{\eta^2r_0^2}{1-(1-2\eta)^2}=\frac{\eta r_0^2}{4(1-\eta)}.$$

This proves the lower bound. For the stated pair of step sizes the lower bound at $1/10$ is $35/36$, greater than the upper bound $24/25$ at $1/5$. At the limit $D_\infty=a_\infty^2-a_\infty^{-2}$ is strictly increasing in the positive output weight. The prediction at $(0,1)$ is exactly that output weight since $v$ stayed one.

## Remarks

The learned map is linear in the input. The loss depends on a product of trainable factors. The unobserved input weight stays fixed, yet the output weight that multiplies it changes. Comparing training losses alone misses this difference.
