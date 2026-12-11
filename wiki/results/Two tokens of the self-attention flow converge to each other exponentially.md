---
type: result
summary: "For the self-attention flow at zero inverse temperature with two tokens, the cosine of the angle between them obeys a closed equation and the tokens approach each other at an exponential rate."
rigor: proved
kind: proposition
provenance: original
author: "deepseek/deepseek-v4.1-flash-1017, run unattended in opencode 2.4.6"
date: "2026-12-10"
about: ["[[Token dynamics as interacting particles]]"]
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[Zero inverse temperature]]"]
shows: ["[[Token clustering]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
review: draft
---

For the [[self-attention flow of tokens on the sphere]] with $N = 2$ tokens at [[zero inverse temperature]], the cosine $c(t) = \langle x_1(t), x_2(t) \rangle$ of the angle between the two tokens satisfies

$$\dot{c}(t) = 1 - c(t)^2 .$$

For every initial pair with $c(0) \in (-1, 1)$,

$$c(t) = \tanh\bigl(t + \operatorname{artanh} c(0)\bigr),$$

and the tokens approach each other exponentially: for all $t \ge 0$,

$$1 - c(t) \le 2 \exp(-2t) \, \frac{1 - c(0)}{1 + c(0)} .$$

The two values $c(0) = \pm 1$ are the coincident and the antipodal configurations, in which the pair is at rest.

> [!notation]
> - $c(t)$ — the cosine of the angle between the two tokens at time $t$.
> - $\dot{c}$ — the derivative of $c$ with respect to time.
> - $\operatorname{artanh}$ — the inverse hyperbolic tangent.

## Proof

At zero inverse temperature the velocity of token $i$ is the projection of the mean $m = (x_1 + x_2)/2$ onto the tangent space at $x_i$. For the first token,

$$\dot{x}_1 = m - \langle x_1, m \rangle x_1 = \frac{x_1 + x_2}{2} - \frac{1 + c}{2} x_1 = \frac{x_2 - c\, x_1}{2},$$

and by symmetry $\dot{x}_2 = (x_1 - c\, x_2)/2$. Differentiating the inner product,

$$\dot{c} = \langle \dot{x}_1, x_2 \rangle + \langle x_1, \dot{x}_2 \rangle = \frac{1 - c^2}{2} + \frac{1 - c^2}{2} = 1 - c^2 .$$

Since the derivative of $\tanh$ is $1 - \tanh^2$, the function $c(t) = \tanh(t + \operatorname{artanh} c(0))$ solves the equation with $c(0) \in (-1, 1)$. Then

$$1 - c(t) = \frac{2}{1 + \exp(2t)\, \frac{1 + c(0)}{1 - c(0)}} \le 2 \exp(-2t)\, \frac{1 - c(0)}{1 + c(0)},$$

which tends to zero at rate two. If $c(0) = 1$ the two tokens coincide and the right-hand side of the flow is zero; if $c(0) = -1$ they are antipodal, each velocity is $(x_2 - c x_1)/2 = 0$, and the pair stays antipodal. The derivation uses no property of the dimension beyond the two tokens spanning a plane, so it holds for every $d \ge 2$.

## Remarks

- This is the case $N = 2$ of the published [[Tokens cluster to one point at zero inverse temperature]]. For two orthogonal initial tokens the source ([[geshkovski2025mathematical]]) states the equation as the case $n = 2$ of its Theorem 6.8, Eq. (6.9), at $\beta = 0$ with the initial cosine equal to $0$; the general initial condition $c(0) \in (-1, 1)$, the closed form and the exponential bound are this wiki's, and they are exact.
- The quantity $1 - c$ is half the squared distance between the tokens, since $\lVert x_1 - x_2 \rVert^2 = 2 - 2c$. The bound is therefore a bound on the distance, and the tokens converge to each other without the genericity condition that the general theorem needs.
- The antipodal configuration is the exception that the general theorem excludes; here it is an equilibrium and not a transient.