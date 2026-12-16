---
type: result
summary: On a normalized linear regression model with isotropic inputs at a constant learning rate with weight decay, the two-dimensional dynamics have a unique nontrivial fixed point that is an unstable spiral source, so the iterates recur.
rigor: proved
kind: theorem
provenance: published
source: "[[amin2026schedule]]"
locator: "Theorem 3.4, Propositions 3.5 and 3.6"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Noiseless linear target]]", "[[Isotropic empirical covariance of the regression design]]"]
models: ["[[Linear regression]]"]
independent-of: [initialization, objective, regime]
uses: ["[[The effective step size of a scale-invariant block obeys an exact recurrence in which the schedule and the norm growth compete]]"]
about: ["[[Effective learning rate of scale-invariant networks]]"]
review: draft
---

Let the model be the normalized linear regression $L(v) = \frac{1}{2n}\lVert Av/\sqrt{v^\top\Sigma v} - y\rVert^2$ on a realizable target $y = A\beta$, so that the loss is positively scale invariant in $v$, and let it be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Weight decay (definition)|weight decay]] of strength $\lambda$ at the constant learning rate $\eta$, with $a = 1 - \eta\lambda \in (0,1)$. Let the inputs be isotropic, $\Sigma = I$. Then the dynamics reduce exactly to the two-dimensional map

$$q_{t+1} = \frac{q_t + s_t(1 - q_t^2)}{\sqrt{1 + s_t^2(1 - q_t^2)}}, \qquad s_{t+1} = \frac{s_t}{a^2\bigl(1 + s_t^2(1 - q_t^2)\bigr)},$$

where $q_t$ is the alignment of the direction with the target and $s_t$ the [[Effective learning rate of a scale-invariant layer|effective step size]]. The map has a unique nontrivial fixed point $(q_\star, s_\star)$, which lies on the switching surface of [[The effective step size of a scale-invariant block obeys an exact recurrence in which the schedule and the norm growth compete]], and an exact period-two orbit on the sphere; the fixed point is an unstable spiral source for every $a \in (0,1)$, its Jacobian having complex-conjugate eigenvalues of modulus $\sqrt{1 + a - a^2} > 1$. The constant-schedule dynamics therefore cannot settle at an interior equilibrium: perturbations grow while rotating, and the iterates recur. A decaying schedule pushes the schedule factor below one and suppresses the instability in the model, with the effective step size decreasing monotonically.

```quote
For all $a\in(0,1)$, the fixed point $(q_{\star},\Phi_{\star})$ is an unstable spiral source. Its Jacobian has complex-conjugate eigenvalues with modulus $\sqrt{1+a-a^{2}}>1$, implying outward growth with rotation.
```

> [!notation]
> - $A$ — the design matrix of the regression, with $\Sigma = \frac{1}{n}A^\top A$ its covariance; the source writes it `A`.
> - $v$ — the weight vector of the regression, the parameter the dynamics act on; the source writes it `w`.
> - $\beta$ — the target coefficient vector, $y = A\beta$; the source writes it `\beta`.
> - $q_t$ — the alignment of the direction of the weights with the target $\beta$ at step $t$.
> - $s_t$ — the effective directional step size, as in [[The effective step size of a scale-invariant block obeys an exact recurrence in which the schedule and the norm growth compete]].
> - $a$ — the decay factor $1 - \eta\lambda$ of one step, held constant by the constant schedule.
> - $q_\star, s_\star$ — the coordinates of the fixed point of the two-dimensional map.

## Proof

In the source, Theorem 3.4 reduces the dynamics to the two-dimensional map when $\Sigma = I$ and the schedule is constant; Proposition 3.5 locates the unique nontrivial fixed point and the period-two orbit; Proposition 3.6 computes the Jacobian at the fixed point and finds its eigenvalues to have modulus $\sqrt{1 + a - a^2} > 1$ for every $a \in (0,1)$, which makes the fixed point a spiral source. The reduction is exact for the model, not an approximation.

## Remarks

- The result is about the solved model, a normalized linear regression with isotropic inputs. The source's Interpretation reads the recurrence seen in trained networks as arising from this geometry — its words are that the recurrent dynamics observed in normalized networks "are not artifacts of noise or approximation, but arise from the discrete-time geometry of scale-invariant optimization" — while its Limitations do not extend the proof to anisotropic covariance or general deep networks. The isotropy and the constant schedule are what make the reduction exact; the source's schedule-aware certificate of Theorem 3.2 covers general schedules on the same model but says nothing about stability of an equilibrium.
- The instability is of the discrete-time map, from the geometry of the sphere and the feedback of the norm on the step size; it is not a statement about noise. The source's stochastic extension characterizes how minibatch noise accumulates through the signed drift margin but leaves its size to the experiment (Theorem 2.3).
- The fixed point lies exactly on the switching surface of the exact schedule law, which the source reads as the local law and the global balance condition being two manifestations of one identity; the balance that [[The gradient-to-weight ratio of a scale-invariant layer under weight decay settles at a value set by the learning rate]] reads as a steady state is, in this model, a point the dynamics leave.
- The source writes the decay factor `a` and the alignment `q`; this wiki's notation registers neither, and the statement declares both above. The learning rate and the decay strength enter only through $a$.