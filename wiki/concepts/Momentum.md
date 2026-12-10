---
type: concept
summary: "Heavy-ball and Nesterov acceleration, and what momentum does and does not buy in deep learning."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]", "[[Stochastic gradient descent]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Momentum carries a fraction of the last step into the next one, so the iterate keeps moving in a direction it has already been going. On a quadratic objective it turns the rate of gradient descent from one minus the inverse condition number into one minus its inverse square root; on two non-convex problems it enters a region where the objective is strongly convex sooner; and on an over-parameterized network it does the same for Nesterov's accelerated gradient. What it does not do is guaranteed to help on a general deep network: the evidence is a handful of worst-case and idealized settings, not a theorem about stochastic training.

**Momentum** is the modification of [[Gradient descent|gradient descent]] and [[Stochastic gradient descent|stochastic gradient descent]] that adds a multiple of the previous step to the current one. It is implemented as a default optimizer in many popular deep-learning libraries ([[liu2022provable]]), and yet the theory of why it helps is thin. The reason is that momentum changes the iteration from a descent on the objective into a dynamical system with its own memory, and the tools that bound gradient descent on a convex objective do not carry over. This page collects what is actually proved: the classical acceleration on quadratics, two non-convex problems where heavy ball enters a benign region faster, and one over-parameterized network where Nesterov's accelerated gradient is accelerated in the condition number. It is explicit about what none of these say about the training of deep networks with noisy gradients.

## Intuition

A gradient step moves the parameters a little against the local slope. Momentum keeps a velocity: the current step is the gradient step plus a fraction of the velocity, and the velocity is the last step plus a fraction of the one before it. Two consequences follow. In a direction where the gradient keeps pointing the same way — a long narrow valley, or a direction in which the loss falls steadily — the steps add up and the iterate moves faster than it would on the gradient alone. In a direction where the gradient flips sign — across a narrow valley — the steps cancel and the oscillation is damped. The velocity also carries the iterate through a region of small gradient, a saddle or a plateau, where a gradient step would nearly stop.

The cost is the same as the benefit. Because the iterate carries memory, it can overshoot: near a minimum the velocity can carry it past the bottom, and if the momentum parameter is too large or the step size too big the iteration diverges where gradient descent would have converged. Momentum is therefore a trade — faster progress along consistent directions and through flat regions, against a smaller stability margin and the risk of overshooting. The formal statements below make this trade precise in the settings where it can be proved.

## The smallest model that shows it

The smallest model that shows acceleration is a two-dimensional quadratic objective,

$$\mathcal{L}(\theta) = \tfrac{1}{2} \lambda_{\min} \theta_1^2 + \tfrac{1}{2} \lambda_{\max} \theta_2^2,$$

with $0 < \lambda_{\min} \le \lambda_{\max}$ the two curvatures, so the condition number is $\kappa = \lambda_{\max} / \lambda_{\min}$. Gradient descent on this objective has a rate that depends on $\kappa$ linearly: the slow direction, with curvature $\lambda_{\min}$, sets a rate of about $1 - \lambda_{\min}/\lambda_{\max}$. Heavy ball and Nesterov's accelerated gradient both replace that with a rate that depends on $\kappa$ as its square root, about $1 - 1/\sqrt{\kappa}$, at the price of a momentum parameter tuned to $\kappa$. The acceleration is a property of the two-dimensional quadratic alone; it does not need a network, a loss or data. The over-parameterized-network result below is this same square-root acceleration, lifted to a network by staying in the linearization where the network behaves like a quadratic in its parameters.

## Formal statement

The definition of the update is the heavy ball method, gradient descent plus a multiple of the last step:

![[Heavy ball momentum]]

The stochastic version, in which the gradient is the gradient of the loss on a minibatch, is [[Stochastic gradient descent with momentum]]; the two are the same update with a noisy or a clean gradient. Nesterov's accelerated gradient is the heavy ball update with the gradient evaluated at a point extrapolated by the momentum, and the [[Nesterov accelerated gradient update|Nesterov accelerated gradient update]] assumption records the two-step form that the network result uses.

The first proved advantage is on a non-convex problem, where the iterate has to find a region in which the objective is well behaved before it can converge. On phase retrieval with Gaussian inputs, heavy ball enters that region sooner than gradient descent, by a factor that grows with the momentum parameter:

![[Heavy ball momentum enters the benign region of phase retrieval faster than gradient descent]]

The same picture holds on the cubic-regularized problem that is the sub-routine of the Nesterov–Polyak method:

![[Heavy ball momentum enters the benign region of the cubic-regularized problem faster than gradient descent]]

The first of these carries an erratum in its source: the proof of Theorem 1 has a bug that the authors were working on at the time of the latest version, so the statement is as the paper states it but rests on a proof the authors flag as flawed.

The third result is an acceleration on a network. On an over-parameterized two-layer ReLU network with a fixed random output layer, trained on the squared loss, Nesterov's accelerated gradient converges linearly at a rate whose dependence on the condition number of the neural tangent kernel is a square root, improving on the linear dependence of gradient descent:

![[Nesterov accelerated gradient trains an over-parameterized two-layer network at a rate accelerated in the condition number]]

## Evidence and limits

The evidence for momentum is threefold and each part has a limit. The classical acceleration on quadratics is exact and classical, but it is a statement about a quadratic objective and a tuned momentum parameter, not about a non-convex loss. The two non-convex results of [[wang2021quickly]] are worst-case guarantees on two specific problems — phase retrieval and cubic-regularized minimization — and the first carries an erratum; they show that momentum can provably help, not that it does on a network. The network result of [[liu2022provable]] is for one architecture, a two-layer fully connected ReLU network with a fixed random output layer, the squared loss, deterministic full-batch training and a width bound that grows as a high power of the sample size; its experiments confirm the ordering NAG over GD on six datasets at width 20,000, but they are not a theorem about deep networks or stochastic training.

What none of these say is what momentum does to stochastic gradient descent on a deep network with a non-convex loss: there is no theorem here that momentum accelerates, or even helps, in that setting. The heavy ball results are deterministic; the network result is full-batch and over-parameterized; the quadratic acceleration is on a quadratic. The page is `partial` for this reason: the mechanism is understood in idealized settings and its effect on the practice that uses it most is not proved.

## Relation to other ideas

- [[Gradient descent]] is the iteration momentum modifies; its stability threshold and its convergence on smooth objectives are what momentum trades against.
- [[Stochastic gradient descent]] and [[Stochastic gradient descent with momentum]] are the noisy setting in which momentum is almost always used, and for which no acceleration theorem is proved here.
- [[Edge of stability]] is the phenomenon at the stability threshold that a large momentum parameter moves; the two are coupled through the step size and the curvature.
- [[Neural tangent kernel (definition)]] is the object whose condition number the network acceleration is stated in: the wide network behaves like a quadratic in its parameters, and the acceleration is the quadratic acceleration read in that quadratic.