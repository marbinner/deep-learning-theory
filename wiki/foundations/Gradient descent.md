---
type: foundation
summary: "The basic iteration, its stability threshold and its convergence on smooth objectives."
aliases: [GD]
home:
  - "[[Foundations]]"
  - "[[Optimization]]"
prerequisites: []
review: draft
---

> [!claim]
> Gradient descent moves the parameters a step against the gradient of the training objective. On an objective whose curvature is bounded above and below it converges, and with a constant step size below two over the upper curvature bound its progress has an exact worst-case rate; above that bound the iteration can diverge, and the [[Edge of stability|edge of stability]] is training that stays at this threshold.

**Gradient descent** is the iteration that a trained network follows when its parameters are moved, at every step, a little against the gradient of the training objective on the whole training sample. It is the optimizer that the rest of this wiki assumes unless it says otherwise, and the questions it raises are the ones every optimizer inherits: how large the step may be, whether the iteration converges, and how fast. The answers depend on the curvature of the objective, which a network objective does not have a global bound on, so the statements below say where each holds. The continuous-time version, [[Gradient flow (definition)|gradient flow]], is gradient descent with the step size sent to zero.

```widget
id: edge-of-stability-sharpness
caption: The sharpness of the training loss of a small tanh network under full-batch gradient descent, at three learning rates. With the smallest rate the sharpness keeps rising; with each of the other two it rises past the threshold $2/\eta$ of that rate and then hovers around it, which is what [[Full-batch gradient descent reaches the edge of stability]] reports and what [[Gradient descent diverges on a quadratic above the stability threshold]] explains on a quadratic. The threshold is the stability threshold of [[Constant step size below the stability threshold]]. This is a simulation of one small network, not an experiment on a trained model.
```

## Definition

Gradient descent on a training objective $\mathcal{L}$ starts from parameters $\theta_0$ and iterates, with a learning rate $\eta > 0$,

$$\theta_t = \theta_{t-1} - \eta \, \nabla_\theta \mathcal{L}(\theta_{t-1}), \qquad t = 1, 2, 3, \dots,$$

so that each step moves the parameters a distance $\eta$ times the gradient of the objective at the current parameters. The gradient is that of the objective on the whole training sample, so the iterates are determined by $\theta_0$, $\eta$ and the sample; a step that estimates the gradient on a minibatch is [[Stochastic gradient descent]]. The whole training sample is the setting of the statements below, and full-batch gradient descent means exactly this iteration.

![[Gradient descent (definition)]]

## Facts used in this wiki

Three facts about the iteration are used across the wiki, and each is a statement of its own.

**The stability threshold.** One step of the descent lemma lowers the objective whenever the step size is below two over the upper curvature bound, and a step above that bound can increase it. This is the range in which every convergence statement below is stated, and it is the threshold that the [[Edge of stability]] is about: a network trained past it has a sharpness that rises to $2/\eta$ and stays there.

![[Constant step size below the stability threshold]]

On a quadratic the threshold is sharp: above it the iteration diverges along the eigenvector of the Hessian whose eigenvalue is past the bound.

![[Gradient descent diverges on a quadratic above the stability threshold]]

And above it, for a twice differentiable loss, gradient descent reaches a stationary point only from a measure-zero set of initializations.

![[Gradient descent cannot converge above the stability threshold]]

**Convergence on a smooth objective.** When the objective's curvature is bounded above and below, gradient descent with a constant step size below the stability threshold has an exact worst-case bound on the smallest gradient norm of its iterates, as a function of the step size, the two curvature bounds and the number of steps. The bound is attained by a function in the class, so it is tight, and the standard smooth bound is the case with no lower curvature bound.

![[Gradient descent with a constant step size has an exact worst-case bound on the gradient norm]]

For a strongly convex objective the best constant step size is the one that minimizes that bound, and it tends to two over the sum of the two curvature bounds as the number of steps grows, giving a linear rate.

![[The optimal constant step size of gradient descent on a strongly convex objective is two over the sum of the curvature bounds]]

**What the iteration selects.** On problems with many solutions, gradient descent does not reach an arbitrary one: from the zero initialization on a least squares loss it converges to the solution of minimum norm, and on linearly separable data it converges in direction to the maximum-margin classifier. These are the implicit-bias results that [[Implicit bias of gradient descent]] collects, and they are stated on the pages [[Gradient descent from zero converges to the minimum-norm least squares solution]] and [[Gradient descent on separable data converges to the maximum-margin direction]].

## Where it is used

- [[Edge of stability]] is the regime past the stability threshold, where the sharpness of a trained network rises to $2/\eta$ and hovers there; the threshold and the divergence above it are the facts it rests on.
- [[Implicit bias of gradient descent]] is the selection the iteration makes among the solutions of an underdetermined problem, and the two results above are its statements for the least squares and the separable case.
- [[Learning dynamics of deep linear networks]] tracks the iterates of gradient descent on a deep linear network, where the objective is not convex but the iteration still converges at a linear rate under conditions that the statements above do not need.
- [[Stochastic gradient descent]] is the iteration with the gradient estimated on a minibatch, and the same threshold and the same questions apply to it.
- [[Convex optimization basics]] states the smoothness and strong convexity conditions that the convergence facts above assume, and the rates they give.