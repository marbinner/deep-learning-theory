---
type: result
summary: The effective directional step size of a scale-invariant block under stochastic gradient descent with weight decay obeys an exact per-step recurrence in which the schedule factor and the norm growth compete, for any schedule.
rigor: proved
kind: theorem
provenance: published
source: "[[amin2026schedule]]"
locator: "Theorem 2.1"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, initialization, objective, regime]
uses: ["[[Effective learning rate of a scale-invariant layer]]"]
about: ["[[Effective learning rate of scale-invariant networks]]"]
review: draft
---

Let one parameter block $v_t \in \mathbb{R}^d \setminus \{0\}$ of the network satisfy [[Output invariant to a scaling of the weights]], so that the loss is unchanged when $v$ is multiplied by any positive constant, and let it be updated by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Weight decay (definition)|weight decay]] of strength $\lambda_t$ at the learning rate $\eta_t$:

$$v_{t+1} = a_t v_t - \eta_t \nabla_v \mathcal{L}(v_t), \qquad a_t := 1 - \eta_t \lambda_t > 0 .$$

Write the polar decomposition $v_t = r_t u_t$ with $r_t = \lVert v_t\rVert$ and $u_t$ on the unit sphere, and let $\bar g_t$ be the rescaled gradient, independent of $r_t$ and tangent to the sphere. Then the effective directional step size $s_t := \eta_t/(a_t r_t^2)$ — the step the direction takes on the sphere, the [[Effective learning rate of a scale-invariant layer|effective learning rate]] of the block with the decay factor — obeys the exact recurrence

$$s_{t+1} = \frac{\beta_t\,s_t}{1 + s_t^2 \lVert \bar g_t\rVert^2}, \qquad \beta_t := \frac{\eta_{t+1}/\eta_t}{a_t\, a_{t+1}},$$

for every schedule of the learning rate and the decay, and whatever the loss beyond its scale invariance. The scalar $\beta_t$, the schedule factor, carries all the forcing of the schedule and the decay; the denominator carries the geometric self-quenching of the norm growth. The step size contracts unconditionally when $\beta_t \le 1$, and when $\beta_t > 1$ it contracts exactly when $s_t \lVert\bar g_t\rVert \ge \sqrt{\beta_t - 1}$: the boundary between the contraction-dominated and the expansion-dominated regime is the switching surface $s_t \lVert\bar g_t\rVert = \sqrt{\beta_t - 1}$.

```quote
The identity is purely algebraic, relying only on scale invariance and the discrete-time update, and holding under arbitrary schedules and stochasticity. It cleanly separates the dynamics into two competing effects: schedule forcing, captured entirely by $B_{t}$, and geometric self-quenching, arising from norm growth. Each step is governed by this one-scalar competition.
```

> [!notation]
> - $v_t$ — the weight vector of one scale-invariant block at step $t$, as in [[Weight decay raises the effective learning rate of a scale-invariant layer]]; the source writes it `w`.
> - $r_t$ — the norm of $v_t$, the radius of the block.
> - $u_t$ — the direction of $v_t$ on the unit sphere.
> - $s_t$ — the effective directional step size: the step the direction $u_t$ takes on the unit sphere, $\eta_t/(a_t r_t^2)$; the source writes it `$\Phi_t$`, which the wiki reserves for a letter of another meaning.
> - $\bar g_t$ — the rescaled gradient at $u_t$: the gradient at the weight scaled to unit norm, independent of $r_t$ and tangent to the sphere.
> - $\beta_t$ — the schedule factor: the ratio of the learning rate at the next step to the current one, divided by the two decay factors $a_t a_{t+1}$; the source writes it `$B_t$`, which the wiki reserves for the batch size.
> - $a_t$ — the decay factor $1 - \eta_t\lambda_t$ of one step.

## Proof

In the source, Theorem 2.1 and the paragraph after it: the polar decomposition of the update separates the direction, which follows a normalized tangent step of size $s_t$, from the radius, which obeys $r_{t+1}^2 = r_t^2 a_t^2(1 + s_t^2\lVert\bar g_t\rVert^2)$; eliminating $r$ between the two gives the recurrence of $s_t$, and the contraction criterion is read off it. The identity is algebraic and holds under arbitrary schedules and stochasticity; no linearization or continuous-time limit is taken.

## Remarks

- The theorem is exact as algebra about one block; what it does not say is where the dynamics go over a long run. The source answers that on a solved normalized-linear model, where the constant-schedule balance point is an unstable spiral source ([[On a normalized linear regression model a constant schedule with weight decay has no stable equilibrium and recurs instead]]).
- The recurrence is the per-step form of the balance that [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]] reads as a steady state: with a constant schedule the fixed point of the recurrence is $s_t\lVert\bar g_t\rVert = \sqrt{\beta_t - 1}$, and the steady state of the gradient-to-weight ratio is the same balance written in the source's variables. The two results agree on where the balance lies; the theorem adds that it is exact at every step and that a schedule moves it.
- The factor $a_t = 1 - \eta_t\lambda_t$ keeps the decay coupled to the learning rate, as in the SGD step of [[Weight decay (definition)]]; the source extends the law beyond SGD through a homogeneous-optimizer template in which the strength of the self-quenching is set by how the update direction scales with the norm (Section 4).
- The source writes the learning rate $\eta_t$ and the decay $\lambda_t$ as time-dependent, and the block as `w`; this wiki writes the learning rate $\eta$ ([[Notation for training]]) and the weight of a scale-invariant layer $v$. The statement keeps the source's time dependence because the schedule is the object of the result.