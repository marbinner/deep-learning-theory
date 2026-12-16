---
type: open-problem
summary: "Can quantities at initialization predict the first training step at which a linearized network makes substantially different predictions from the network it approximates?"
home: "[[Open problems]]"
prerequisites: ["[[Linearized networks]]", "[[Lazy training]]", "[[Finite-width corrections]]"]
status: open
review: draft
---

> [!open]
> Can a quantity computed from the initialization of a finite network and its training setup predict the first training step at which the linearized network makes predictions substantially different from those of the network it approximates, under a stated distance and threshold?

## The question

Let $f(x;\theta)$ be a network with parameters initialized at $\theta_0$, and let $q_t$ be its [[Linearized network (definition)|linearized network]] at $\theta_0$, trained by the same algorithm. At the beginning of training $q_0=f(\cdot;\theta_0)$, and for a network in a [[Lazy training|lazy regime]] the two models stay close for a long time. The question asks for the first step at which their predictions cease to be close by a substantial amount, and in particular whether quantities available at initialization can predict that step.

No source in the wiki states this as a conjecture with a single precise hypothesis. Several choices must be made before the question has a definite answer: which inputs are compared (the training inputs, a held-out set, or the population), which norm or threshold defines a substantial difference, whether training is measured in discrete steps or continuous time, how random fluctuations over initialization and minibatches are treated, and whether the prediction may use only the initialization quantities of the model, loss and optimizer or also the observed trajectory.

## What is known

**A criterion at initialization for staying near the linearization.** For a general differentiable model $h$, [[chizat2019lazy]] defines the [[Inverse relative scale]] $\kappa_h(\theta_0)$ as the distance from the initial output to the target times the norm of the second differential over the square of the norm of the first differential, and shows that a small value is a sufficient condition for [[Lazy training|lazy training]] when the loss is the [[Squared loss|square loss]]. For the model scaled by an output factor $\alpha$, the quantity decreases as $1/\alpha$ while $\lVert \alpha h(\theta_0)-y^\star\rVert$ stays bounded ([[Large output scale]]).

![[Inverse relative scale]]

**Finite-horizon bounds from initialization quantities.** For the square loss and a model trained by gradient flow on the objective scaled by an output factor $\alpha$, [[chizat2019lazy]] prove a quantitative bound: over a horizon corresponding to $N$ steps, the relative gap between the scaled model and its linearization grows only as $N^2/\alpha$ times the local initial quantities, provided $\alpha$ is large enough for that horizon ([[Scaling the output of a model with a square loss stays close to its linearization]], Theorem 2.3). The bound involves the local Lipschitz constants of $h$ and $\mathrm{J}h$ on a ball around $\theta_0$, the radius of that ball, the number of steps $N$, the output scale $\alpha$ and the initial distance to the target. This is a sufficient bound on the gap at a chosen horizon, so it bounds how long the linearization is guaranteed to stay within a tolerance; it does not identify the actual first step at which a given run departs.

![[Scaling the output of a model with a square loss stays close to its linearization]]

For a general loss and a model with $h(\theta_0)=0$, the same source proves an $O(1/\alpha)$ bound over any fixed time horizon, with constants that may grow exponentially with the horizon ([[Scaling the output of a model makes its gradient flow track the linearization]], Theorem 2.2). Under a smooth strongly convex loss, a surjective differential at initialization and an initialization satisfying $\lVert h(\theta_0)\rVert \le C_0$ with $\alpha > \lVert y^\star\rVert/C_0$, the scaled output converges linearly to the minimizer for all $t\ge0$; if moreover $h(\theta_0)=0$, the model stays within $O(1/\alpha)$ of its linearization uniformly for $t\ge0$, the parameter displacement is $O(1/\alpha)$ uniformly for $t\ge0$, and the parameter difference from the linearized flow is $O(\log\alpha/\alpha^2)$ uniformly for $t\ge0$ ([[Training a strongly convex loss in the lazy regime converges linearly]], Theorem 2.4). For the under-parameterized case, the source gives only a qualitative statement and notes that quantitative statements would involve the smallest positive singular value of the differential at $\theta_0$, which is difficult to control.

![[Scaling the output of a model makes its gradient flow track the linearization]]

![[Training a strongly convex loss in the lazy regime converges linearly]]

**Uniform-in-time control from width.** In the [[NTK parameterization]], for a fully connected network whose hidden layers all have the same width $m$, a positive smallest eigenvalue of the limiting tangent kernel, and gradient descent or gradient flow on the square loss with learning rate below the critical value, [[lee2019wide]] prove that the difference between the trained network and its linearization, the scaled parameter displacement and the change of the tangent kernel are all $O(m^{-1/2})$ uniformly for all $t\ge 0$, with probability tending to one ([[A trained network stays within O(m to the minus one half of its linearization as the width grows)]], Theorem 2.1).

![[A trained network stays within O(m to the minus one half of its linearization as the width grows)]]

In the infinite-width limit, on any finite time interval over which the integral of the norm of the training direction stays stochastically bounded, the tangent kernel stays equal to its initial value and the network output evolves by kernel gradient descent with that fixed kernel ([[The neural tangent kernel stays constant during training in the infinite-width limit]]).

![[The neural tangent kernel stays constant during training in the infinite-width limit]]

**How long a finite-width approximation remains controlled.** [[huang2020dynamics]] describe finite-width gradient flow by the [[Neural tangent hierarchy]] and prove that truncating the hierarchy at an even order $\chi$ approximates the output and tangent-kernel dynamics with error bounded by a polynomial in $t$ divided by a power of the width, provided the time satisfies a constraint that depends on the width, $m$, the sample size $n$, the smallest eigenvalue of the initial kernel and $\chi$ ([[The truncated neural tangent hierarchy approximates training up to a width-dependent time]], Theorem 2.6). The admissible time grows like a power of the width divided by logarithmic factors, and the error at a fixed time can be made arbitrarily small by taking $\chi$ large enough. The source reads this as saying that wider networks are approximated by the truncated dynamics for longer time and with smaller error. This is a bound on the time over which a finite-width kernel description is valid, not a prediction of the first step at which the network's predictions depart from its first-order linearization.

![[The truncated neural tangent hierarchy approximates training up to a width-dependent time]]

**Depth against width at initialization and the first step.** [[hanin2019finite]] show that width alone does not make the kernel deterministic when depth grows with it. For a fully connected ReLU network with a symmetric unit-variance initialization and finite fourth moment, the ratio of the second moment of the on-diagonal neural tangent kernel at initialization to its squared mean grows exponentially in the depth-to-width ratio ([[The neural tangent kernel is random at initialization when depth and width grow together]], Theorem 1). In particular, when all hidden widths equal $m$ and the depth is $L$, the ratio is proportional to $\exp(5L/m)$, so the kernel does not converge to a constant in the double-scaling limit where $L/m$ has a finite positive limit. Under the square loss and one SGD step on a batch of size one, the source computes the mean first-step change of the on-diagonal kernel and finds the same exponential factor in $L/m$: when the input dimension is comparable to the depth, the ratio of the expected update to the initial kernel scales as $L^2/(m d)\exp(5L/m)$ ([[One step of stochastic gradient descent changes the expected neural tangent kernel by an exponential in depth over width]], Theorem 2). These results are for the kernel at initialization and its mean after one step, not for the difference between network and linearized predictions.

![[The neural tangent kernel is random at initialization when depth and width grow together]]

![[One step of stochastic gradient descent changes the expected neural tangent kernel by an exponential in depth over width]]

**Empirical finite-width agreement and its breakdown.** For fully connected, convolutional and wide residual networks trained with small learning rates, [[lee2019wide]] find that the trajectories of outputs and weights agree closely with those of the linearized model (trained directly by the same optimizer in Figures 4, S2 and S3 and by its analytic dynamics in Figure 3), that the discrepancy falls as width grows and grows with the size of the dataset ([[Finite-width networks follow the dynamics of their linearization]], Section 3). In the cross-entropy experiments with a fully connected $\tanh$ network, however, some logits grow indefinitely at late times and the error between network and linearization becomes much worse if the two models deviate significantly before the logits enter that regime; for wider networks the deviation appears at a later point in training ([[The gap between a network and its linearization widens at late times under cross-entropy loss]], Section 3 and Figure S4). These are empirical observations across chosen architectures and optimizers, not a calibrated predictor of the first step at a given initialization.

![[Finite-width networks follow the dynamics of their linearization]]

![[The gap between a network and its linearization widens at late times under cross-entropy loss]]

## What a solution would have to show

A solution would have to define the prediction target precisely: a distance or threshold on predictions, the inputs on which predictions are compared, and whether time is counted in gradient-flow units or discrete optimization steps. It would then give a quantity or inequality computed from the initialization of the model, objective and optimizer whose value determines or tightly bounds the first step at which that distance crosses the threshold.

The existing results leave several gaps that such a solution would have to close:

- The bounds of [[chizat2019lazy]] certify that the gap stays below a tolerance for a horizon chosen in advance, and their constants depend on the horizon (exponentially in general, polynomially for the square loss); they do not predict the first crossing at a fixed finite initialization, nor are the sufficient initialization conditions necessary.
- The uniform-in-time bounds of [[lee2019wide]] and the infinite-width kernel result of [[jacot2018neural]] take a limit in width or scale, and therefore give $O(m^{-1/2})$ or vanishing discrepancies rather than a finite-width first step; the empirical results of [[lee2019wide]] show the finite-width discrepancy depends on width, dataset size and loss, but do not turn that dependence into a prediction rule.
- The width-dependent time of [[huang2020dynamics]] controls an asymptotic approximation of the finite-width kernel dynamics, not the prediction difference between the network and its first-order linearization, and leaves constants and lower-order dependence implicit.
- The depth-to-width corrections of [[hanin2019finite]] identify initialization quantities that make the kernel random and its mean first update large, but a change in the kernel after one step is not the same as a substantial difference in predictions, and a single-step mean does not determine the time of departure.

An answer could be a theorem giving matching upper and lower bounds on the first departure step from initialization quantities, or an empirical law that predicts that step across architectures and optimizers with accuracy checked on held-out runs. It could also be negative: a construction showing that two runs with the same initialization quantities but different data, loss or optimizer have arbitrarily different first departure steps, so that no function of the initialization quantities alone can predict the lifetime.

## Approaches tried

- **Local criterion and finite-horizon ODE comparison.** [[chizat2019lazy]] compare the gradient flow of a scaled model with that of its linearization using the local Lipschitz constants of the model and its differential at initialization. The method yields the inverse relative scale criterion and polynomial-in-time bounds for the square loss, and uniform-in-time convergence under strong convexity; it stops at sufficient bounds for the norm of the discrepancy rather than at the first time a prediction threshold is crossed.

- **Uniform-in-time stability in the width limit.** [[lee2019wide]] combine global convergence of overparameterized networks and stability of the neural tangent kernel with a Grönwall argument to bound the output discrepancy uniformly in time by $O(m^{-1/2})$ ([[A trained network stays within O(m to the minus one half of its linearization as the width grows)]]). [[jacot2018neural]] prove the corresponding finite-horizon constancy of the kernel in the infinite-width limit ([[The neural tangent kernel stays constant during training in the infinite-width limit]]). Both results take a width limit and do not yield a finite-width lifetime formula.

- **Higher-order kernel hierarchy and truncation.** [[huang2020dynamics]] derive the neural tangent hierarchy for finite-width gradient flow and bound the error of truncating it at a fixed order. The result gives an explicit width-dependent time interval and truncation error, showing that wider networks admit controlled approximations for longer times ([[The truncated neural tangent hierarchy approximates training up to a width-dependent time]]); it stops at the kernel hierarchy and its truncation rather than at the network's first-order prediction discrepancy.

- **Depth-to-width corrections and one-step kernel change.** [[hanin2019finite]] compute the mean and variance of the on-diagonal kernel at initialization and the mean of its first SGD update by a sum-over-paths expansion. This identifies the depth-to-width ratio as an initialization quantity that can make the kernel random and change on the first step, but the computation concerns the kernel, not the output predictions, and only the mean one-step update.

- **Direct comparison of training trajectories.** [[lee2019wide]] train networks and their linearizations side by side across fully connected, convolutional and residual architectures, optimizers and losses, and report agreement that improves with width and worsens with dataset size, with late-time divergence under cross-entropy when early deviations occur. This documents that the departure is finite-size and loss-dependent without providing a formula for its first step.
