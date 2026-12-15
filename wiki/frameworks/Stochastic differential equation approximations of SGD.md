---
type: framework
summary: "Continuous-time models of SGD and the conditions under which they are valid."
home:
  - "[[Frameworks]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Gradient descent]]"]
aliases: [Stochastic differential equations for SGD]
review: draft
---

> [!claim]
> At a small constant learning rate, the distribution of the SGD iterates over a fixed time interval is close to that of a stochastic differential equation whose drift is the gradient of the loss and whose noise covariance per unit time is the learning rate times the covariance of the minibatch gradient; near a minimum the equation becomes linear, its stationary covariance sets the size of the fluctuations, and the learning rate that brings that distribution closest to the posterior is set by the trace of the noise covariance together with the batch and sample sizes and the number of parameters.

**Stochastic differential equation approximations of SGD** replace the discrete iteration by a continuous-time process and compute with the process instead of the iterates. The replacement is an approximation in distribution, not pathwise: the noise that drives the equation is independent of the noise of the iteration, and what the two share is the law of their values at each time ([[li2017stochastic]], Definition 1). The approximation is useful for two things that a bound on the training loss does not give. It computes the size of the fluctuations that a constant learning rate produces around a minimum, as a function of the learning rate, the batch size and the curvature ([[mandt2017stochastic]], Section 3.2). And it turns the learning rate and the momentum into controls of a differential equation, so that optimal control yields schedules ([[li2017stochastic]], Sections 4.1 and 4.2).

The approximation is not a large-width limit. It keeps the model and the training sample fixed and takes the learning rate to zero over a fixed interval of time ([[li2017stochastic]], Theorem 1); the [[Mean-field limit]] and [[Dynamical mean-field theory]] do the opposite, growing the width or the dimension instead of sending the learning rate to zero. The conditions that make the approximation valid are the subject of this page, and so are the places where they fail: the result is local in time, it needs a small learning rate, and the Gaussian form of the noise is an assumption that the measurements collected on [[Heavy-tailed gradient noise]] do not fit.

## The idea

### One step as a drift and a noise

Write the objective as an average of per-example losses, and one SGD step as the full gradient step plus the error of the batch. The error is centred, and its covariance is the [[gradient noise covariance]] that the continuous-time model needs.

![[Gradient noise covariance]]

A batch of $B$ examples has [[gradient noise covariance|gradient covariance]] $C/B$. This is why the learning rate and the batch size enter the fluctuation results together: the ratio $\eta/B$ is the leading factor of the [[noise scale of the SGD trajectory]] when the batch is much smaller than the sample.

### The modified equation

If the noise were Gaussian and the step were small, the iteration would be the Euler–Maruyama discretization of an equation with drift $-\nabla_\theta\mathcal{L}$ and diffusion coefficient $(\eta C)^{1/2}$ ([[li2017stochastic]], Section 2). The stochastic modified equation is that equation with a correction in the drift. It is the stochastic counterpart of the modified equation of [[Backward error analysis of gradient descent]]: at a finite step the iteration is not exactly the discretization of gradient flow, and the correction absorbs the leading difference.

![[Stochastic modified equation]]

The order-one equation has the plain gradient drift. The order-two equation adds a drift of order $\eta$ along the gradient of the squared gradient norm, the same correction that the deterministic modified equation carries. The source uses the second-order equation for quantitative calculations and the first-order one for control, where the order of accuracy matters less ([[li2017stochastic]], Section 2).

### What "approximates" means

The comparison is between expectations of smooth functions of the two processes, uniformly over a fixed time interval, and it is quantitative in the learning rate ([[order of weak approximation]]).

![[Order of weak approximation]]

Individual paths need not be close: the equation can be a good model of the distribution of the iterates while its sample paths differ from theirs ([[order of weak approximation]]). The noise of the equation is a fresh Wiener process, not the sequence of minibatch errors that the iteration actually draws.

### The approximation theorem

The theorem makes the comparison precise: the equation of order one or two is a weak approximation of the same order.

![[The stochastic modified equation is a weak approximation of SGD]]

The result is asymptotic in the learning rate and non-asymptotic in the number of steps: the error is bounded uniformly over all steps up to a fixed terminal time, with a constant that may depend on that time. It does not require convexity of the objective. The source notes that gradient flow is also a first-order weak approximation, and that the first-order equation differs from it in the constant of the error rather than in the order, because its noise term is the actual gradient noise covariance ([[li2017stochastic]], Remark 4).

![[The gradient flow is also a first-order weak approximation of SGD]]

The theorem's regularity conditions are the price: the objective and its per-example terms need Lipschitz gradients and derivatives up to order seven of polynomial growth, and their gradients may grow at most linearly (Theorem 1).

## A worked example

The paper's exactly solvable case is a one-dimensional quadratic with two symmetric per-example losses ([[li2017stochastic]], Section 3.1). The second-order equation is then an Ornstein–Uhlenbeck process, and its mean and variance are elementary.

![[The stochastic modified equation of a one-dimensional quadratic is an Ornstein-Uhlenbeck process]]

The mean falls to the minimum at rate $2(1+\eta)$ and the variance rises from zero to $\eta/(1+\eta)$, which is of the order of the learning rate ([[The stochastic modified equation of a one-dimensional quadratic is an Ornstein-Uhlenbeck process]]). The two phases are the descent phase, in which the mean moves and the variance is still small, and the fluctuation phase, in which the variance is near its limit and the mean is small compared with the fluctuations.

![[Descent-fluctuation transition]]

The transition time is where the standard deviation of the solution equals the distance of its mean from the minimum. The source compares the predicted mean and variance with 5000 runs of SGD at a learning rate of $5\times10^{-3}$, and its Figure 1 marks the predicted step $k^\star=t_{\mathrm{c}}/\eta$ on fifty sample paths, where the paths turn from descent to fluctuations ([[li2017stochastic]], Section 3.1 and Figure 1). It also compares the moments of the SGD iterates with those of the equation and of its asymptotic expansion on a two-dimensional objective with a complex landscape at a learning rate of $10^{-4}$, averaged over $10^3$ runs (Section 3, Figure 2), and observes that the weak error of the order-one and order-two equations decreases like a power of the learning rate over $10^{12}$ sample paths (Figure 7).

The same linearization in several dimensions gives the stationary covariance of constant SGD near a minimum ([[Constant-step-size SGD has a Gaussian stationary distribution]]). The equation is linear, so its stationary distribution is Gaussian and its covariance solves a Lyapunov equation driven by the gradient noise covariance; the result writes the covariance of one example's noise as $Q$, the $C$ of [[Gradient noise covariance]].

![[Constant-step-size SGD has a Gaussian stationary distribution]]

The covariance is proportional to $\eta/B$ and inversely proportional to the curvature, so a larger learning rate or a smaller batch makes the iterates fluctuate farther, and the covariance falls as the curvature rises ([[Constant-step-size SGD has a Gaussian stationary distribution]]). When the gradient noise covariance equals the Hessian, the solution is isotropic, with covariance $\eta/(2B)$; that is the case computed on [[Implicit regularization of SGD]].

## What it has explained

### The size of the fluctuations at a constant learning rate

A constant learning rate does not converge to the minimum: the iterates settle into a stationary distribution whose covariance is the one above ([[Constant-step-size SGD has a Gaussian stationary distribution]]). The framework gives that covariance as the solution of a Lyapunov equation near a minimum, and from it reads off the size of the ball in which the iterates fluctuate as a function of $\eta$, $B$ and the curvature. The ratio $\eta/B$ that appears here is the leading factor of the [[noise scale of the SGD trajectory]], and the page [[Batch size and learning rate scaling]] collects the empirical scaling rules for the two.

### Schedules from optimal control

The continuous formulation makes the learning rate a control variable of a differential equation, and in the controlled equation it multiplies both the drift and the noise ([[li2017stochastic]], Section 4.1.1). For a quadratic objective with a constant noise covariance, the source solves the control problem that minimizes the expected loss at the end of a fixed time: the optimal policy keeps the maximum learning rate while the objective is far above the noise, and decays it like $1/t$ after the onset of fluctuations ([[li2017stochastic]], Section 4.1.2, Eq. 13 and the annealing schedule that follows it). The analogous construction for momentum gives the momentum parameter that maximizes the initial rate of descent; beyond it the eigenvalues of the moment equation become complex and the descent oscillates while the asymptotic fluctuations grow ([[li2017stochastic]], Section 4.2.2, Eq. 19). The paper reports that the resulting controlled algorithms are robust to the choice of learning rate on MNIST and CIFAR-10, with test accuracies comparable to tuned Adam and Adagrad ([[li2017stochastic]], Sections 4.1.4 and 4.2.4, Table 1).

### Approximate Bayesian inference

If the training objective is the negative log-joint of a Bayesian model and the loss is quadratic near its minimum, the stationary distribution of constant SGD is a Gaussian, and its covariance can be compared with the posterior ([[The KL-optimal constant learning rate is set by the trace of the noise covariance]]). Tuning the learning rate is then a variational problem: choose the rate that minimizes the Kullback–Leibler divergence from the stationary distribution to the posterior.

![[The KL-optimal constant learning rate is set by the trace of the noise covariance]]

The optimal rate is proportional to the batch size over the sample size and to the number of parameters over the trace of the noise covariance. The source reports that the predicted covariance of the stationary distribution agrees with the empirical covariance of linear and logistic regression on three datasets ([[mandt2017stochastic]], Section 7.1). The reading of training as approximate sampling is developed on [[Bayesian deep learning]] and [[SGD as a Bayesian sampler]].

### Momentum and other algorithms

Momentum adds a velocity to the iteration. The source's continuous-time version is a couple of equations for the velocity and the parameters, and its stationary covariance is the same Lyapunov equation with the noise covariance divided by the damping coefficient ([[mandt2017stochastic]], Section 4.3, Eq. 25). Momentum changes the scale of the stationary covariance, not its shape, in that model. The same formalism analyses stochastic-gradient Langevin dynamics at a constant rate: its stationary covariance is the posterior covariance plus a correction of order $\eta$, so a finite learning rate overestimates the posterior covariance ([[mandt2017stochastic]], Section 5.1).

## Relation to other ideas

- [[Dynamical mean-field theory]] and the [[Mean-field limit]] are limits in which a size of the model or of the data grows, not in which the learning rate falls. The SDE approximation is a small-learning-rate limit at a fixed width and sample. The two descriptions are not the same statement, and each holds under its own conditions.
- [[Backward error analysis of gradient descent]] is the deterministic version of the modified equation: it adds a term of order $\eta$ to the drift of gradient flow. The SDE approximation adds the gradient noise to that picture. The source calls its own equations a stochastic parallel of the method of modified equations of numerical analysis; that the second-order equation carries the same order-$\eta$ drift correction as the deterministic one is this wiki's reading, which neither source makes.
- [[Implicit regularization of SGD]] is where the stationary covariance is used to compare minima of different widths; the isotropic version of the covariance is the computation there, which [[jastrzebski2018three]] derives and [[mandt2017stochastic]] states under its Assumption 5.
- [[SGD noise]] is the object the equation's noise term models: the scale and covariance of the minibatch gradient noise.
- [[SGD as a Bayesian sampler]] is the hypothesis that the stationary distribution of SGD is a posterior; the KL-optimal learning rate above is the one that, within the quadratic approximation, brings the stationary distribution closest to the posterior.
- [[Heavy-tailed gradient noise]] records the measurements that the Gaussian noise assumption does not fit; the equation's noise is Gaussian by construction.
- [[Edge of stability]] is the regime of learning rates above the stability threshold, which the small-learning-rate condition excludes. Neither source mentions the edge of stability; the link is this wiki's own.
- [[Noise scale of the SGD trajectory]] is the quantity $\eta(n/B-1)$, of which the ratio $\eta/B$ in the fluctuation results is the leading term when the batch is much smaller than the sample.

## Where it stops working

**The result is local in time.** The theorem bounds the error over a fixed interval, with a constant that depends on the terminal time. The source says explicitly that it does not prove the approximation for a fixed learning rate and an arbitrary time, and that systems can be constructed in which both the equation and its asymptotic expansion fail at a large enough time ([[li2017stochastic]], Remark 3). The approximation is not a convergence result and says nothing about the endpoint of a long run.

**The learning rate must be small.** The theorem requires $0<\eta<1$ ([[li2017stochastic]], Theorem 1), and the error is a power of the learning rate, and the small-learning-rate condition is what makes the correction meaningful. At a learning rate near or above the stability threshold the small-learning-rate condition is not met, and the theorem does not apply; that regime is the subject of [[Edge of stability]].

**The objective must be regular.** The theorem assumes Lipschitz gradients, derivatives up to order seven of polynomial growth and gradients growing at most linearly ([[li2017stochastic]], Theorem 1). The source says the linear-growth condition may exclude objectives that grow faster than quadratic, and that it can be relaxed if an invariant distribution concentrates on a compact set (Remark 5). Its numerical example violates the growth condition and still shows the predicted order of convergence, which is an observation from one experiment, not a proof (Figure 7b).

**The noise is assumed Gaussian.** The Gaussian form is the central limit theorem applied to the sum of the minibatch's independent contributions; the source states it as an assumption ([[mandt2017stochastic]], Assumption 1). Measurements of the gradient noise of trained networks find tails far heavier than a Gaussian's, as the wiki records on [[Heavy-tailed gradient noise]]. The equation has Gaussian noise by construction, so it does not model that regime. The two sources take different positions on the noise of the iteration: the approximation theorem of [[li2017stochastic]] states no distributional assumption on the gradient noise, its conditions being on the objective and its per-example losses and the noise entering the equation only through its covariance, while [[mandt2017stochastic]] assumes the Gaussian form (Assumption 1) and its stationary results rely on it. The comparison is this wiki's; neither source discusses the other, and neither says what happens to the approximation under heavy tails.

**The near-minimum results describe a neighbourhood.** The constant covariance and the quadratic loss are approximations around a minimum. The source says the assumptions are often violated in the early search phase, where the iterates are far from a minimum, and that it has nothing general to say there ([[mandt2017stochastic]], Section 3.2). The picture of a whole run as a search, a directed descent and a stationary phase is the source's qualitative discussion of its assumptions, not a result that covers the search.

**The framework says nothing about generalization.** Its statements are about the distribution of the parameters. Neither source derives a bound on the test loss from the equation. The Bayesian reading compares the stationary distribution with a posterior; it does not say that the posterior is a good predictor.
