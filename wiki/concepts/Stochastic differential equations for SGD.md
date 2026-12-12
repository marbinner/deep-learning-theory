---
type: concept
summary: "The stochastic differential equation that a small-learning-rate SGD iteration is close to in distribution, what its solution says about the run, and where the approximation stops."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Gradient descent]]"]
frameworks: ["[[Stochastic differential equation approximations of SGD]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A stochastic gradient descent run with a small constant learning rate has, over a fixed time interval, the distribution of an Itô diffusion whose drift is the gradient of the loss and whose noise covariance per unit time is the learning rate times the gradient noise covariance; the equation can be solved in the smallest models, and its solution says when the descent ends and the fluctuations begin, how large the fluctuations are, and how to tune the learning rate to match a posterior.

**Stochastic differential equations for SGD** are continuous-time equations that a discrete SGD run is approximated by in distribution, and the study of what the approximation captures. One step of [[Stochastic gradient descent (definition)|SGD]] is a gradient step plus the error of the minibatch, and at a small learning rate the iteration is the Euler–Maruyama discretization of a stochastic differential equation with that drift and noise ([[li2017stochastic]], Section 2); the error is centred — the batch is drawn uniformly — and its covariance is $C/B$, where $C$ is the [[gradient noise covariance]] of one example and $B$ the batch size, because the batch average of $B$ independent per-example gradients has its covariance divided by $B$ ([[mandt2017stochastic]], Assumption 1). The equation is an approximation in distribution, not pathwise: its noise is a fresh [[Standard Brownian motion|Brownian motion]], independent of the minibatch errors of the run, and what the two share is the law of their values at each time.

The approximation matters because the equation can be computed with where the iteration cannot. Its solution gives the size of the fluctuations that a constant learning rate produces around a minimum as a function of the learning rate, the batch size and the curvature ([[mandt2017stochastic]], Section 3.2); it turns the learning rate and the momentum into controls of a differential equation, so that optimal control yields schedules ([[li2017stochastic]], Sections 4.1 and 4.2); and it makes the stationary distribution of constant SGD a Gaussian that can be compared with a Bayesian posterior ([[mandt2017stochastic]], Section 4). The framework page [[Stochastic differential equation approximations of SGD]] collects the equations and the conditions under which they are valid; this page is the concept behind them: what the approximation is, what it explains, and where it stops.

## Intuition

A minibatch gradient is the full gradient plus an error. The error is centred — the batch is drawn uniformly — and its covariance is $C/B$, where $C$ is the [[gradient noise covariance]] of one example and $B$ the batch size: the batch average of $B$ independent per-example gradients has its covariance divided by $B$ ([[mandt2017stochastic]], Assumption 1). One step of SGD is therefore one step of [[Gradient descent (definition)|gradient descent]] plus a random displacement: the update multiplies the gradient error by the learning rate, so the displacement has covariance of order $\eta^2 C/B$ and standard deviation of order $\eta\sqrt{C/B}$, and the two effects add up over steps.

A diffusion is what you get when you repeat that step infinitely often and shrink its size. Replace each step by an infinitesimal change: the mean displacement per unit time is the drift $-\nabla_\theta\mathcal{L}$, and the variance of the displacement per unit time is $\eta C$ — the learning rate times the gradient noise covariance. The continuous-time process with those two numbers is an [[Ito diffusion|Itô diffusion]] driven by a [[Standard Brownian motion|Brownian motion]], and the question is whether the iteration, at a small learning rate over a fixed time, has the same distribution as that process.

The answer is yes to a precision that can be stated: the expectations of test functions of polynomial growth — with their derivatives up to order six also of polynomial growth — of the two agree to a power of the learning rate, uniformly over all steps up to a fixed terminal time ([[The stochastic modified equation is a weak approximation of SGD]]). The word *weak* marks what is compared: distributions, not paths. The noise of the equation is independent of the noise of the iteration, so the comparison is of distributions, not paths; the equality is of laws, at each time.

Two consequences make the approximation worth its conditions. The first is that the equation is linear near a minimum, and the linear equation — an [[#The smallest model that shows it|Ornstein–Uhlenbeck process]] — is solvable: its stationary distribution is Gaussian, with a covariance that the learning rate, the batch size and the curvature set ([[Constant-step-size SGD has a Gaussian stationary distribution]]). The second is that the learning rate enters the equation as a control: it multiplies the drift and the noise together, so a schedule that is optimal for the equation is a policy for the iteration, and optimal control computes it ([[li2017stochastic]], Section 4.1).

## The smallest model that shows it

Take the smallest objective on which the equation is exactly solvable: one parameter, two training examples, and a quadratic loss. The per-example losses are

$$\ell_1(\theta)=(\theta-1)^2-1,\qquad \ell_2(\theta)=(\theta+1)^2-1,$$

so that $\mathcal{L}(\theta)=\frac{1}{2}(\ell_1+\ell_2)=\theta^2$, with its minimum at $\theta=0$. Each per-example gradient is $2(\theta\mp 1)$, so the gradient noise covariance is the constant $C=4$: the two minibatches of size one give gradients $2(\theta-1)$ and $2(\theta+1)$, whose average is $2\theta$ and whose spread around it is always $2$. The [[stochastic modified equation]] of order two is then linear,

$$\mathrm{d}\tilde\theta_t=-2(1+\eta)\,\tilde\theta_t\,dt+2\sqrt{\eta}\,dZ_t,\qquad \tilde\theta_0=\theta_0,$$

an [[Ito diffusion|Itô diffusion]] with a drift that pulls towards zero and a noise that pushes away, and it is an [[Ito diffusion|Ornstein–Uhlenbeck process]]: a Brownian motion under a restoring force. Its solution is Gaussian at every time,

$$\tilde\theta_t\sim\mathcal{N}\Bigl(\theta_0\,\exp\bigl(-2(1+\eta)t\bigr),\ \frac{\eta}{1+\eta}\bigl(1-\exp\bigl(-4(1+\eta)t\bigr)\bigr)\Bigr),$$

which is the content of the result below.

![[The stochastic modified equation of a one-dimensional quadratic is an Ornstein-Uhlenbeck process]]

Two phases are visible in the solution. The mean $\theta_0\exp(-2(1+\eta)t)$ falls to the minimum at rate $2(1+\eta)$ — the learning rate makes the descent slightly faster than gradient flow's rate $2$. The variance rises from zero and saturates at $\eta/(1+\eta)$, of order $\eta$: the fluctuations are the size of the learning rate, and they stop growing. The time at which the standard deviation of the solution equals the distance of its mean from the minimum is

$$t_{\mathrm{c}}=\frac{1}{4(1+\eta)}\log\Bigl(1+\frac{\eta+1}{\eta}\,\theta_0^2\Bigr),$$

and before it the descent dominates, after it the fluctuations dominate. This is the [[descent-fluctuation transition]] in its exact form; the source verifies the predicted mean, variance and transition step against 5000 runs of SGD at learning rate $5\times10^{-3}$, with the predicted transition step $k^\star=t_{\mathrm{c}}/\eta$ marking where sample paths turn from descent to fluctuations ([[li2017stochastic]], Section 3.1 and Figure 1).

The same linearization in several dimensions, without the solvability of the one-dimensional case, gives the stationary distribution of constant SGD near a minimum: the equation is linear, so its stationary distribution is Gaussian and its covariance solves a Lyapunov equation driven by the gradient noise covariance ([[Constant-step-size SGD has a Gaussian stationary distribution]]).

![[Constant-step-size SGD has a Gaussian stationary distribution]]

The covariance is proportional to $\eta/B$ and inversely proportional to the Hessian: the source reads this scaling off the Lyapunov equation without solving it. In the one-dimensional example the stationary variance of the second-order equation is the limit $\eta/(1+\eta)$ of the variance above; to leading order in the learning rate it is the $\eta$ that the Lyapunov equation gives for the first-order equation, the difference being the order-$\eta$ drift correction of the second-order equation, which the first-order equation does not carry.

## Formal statement

The approximation is a statement about distributions over a fixed time interval, and it is quantitative in the learning rate. The comparison itself is the [[order of weak approximation]]: an equation is an order-$\alpha$ weak approximation of the iteration when the expectations of test functions in the class $G$ of its solution are within a constant times $\eta^\alpha$ of those of the iterates, uniformly over the steps up to a fixed terminal time.

![[Order of weak approximation]]

The theorem that makes the comparison precise says that the [[stochastic modified equation]] of order one or two is a weak approximation of that order, under conditions of regularity on the objective and its per-example losses.

![[The stochastic modified equation is a weak approximation of SGD]]

The conditions are the price: Lipschitz gradients, derivatives up to order seven of polynomial growth, gradients that grow at most linearly, and a test function whose derivatives up to order six are of polynomial growth. The source notes that the growth condition may limit the theorem to objectives that grow at most quadratically, and suggests that it can be relaxed when an invariant distribution concentrates on a compact set, though it leaves the details to further work ([[li2017stochastic]], Remark 5).

The source observes in a remark that the noise term is not what makes the equation an approximation: remove it and the equation becomes [[Gradient flow (definition)|gradient flow]], which is also a first-order weak approximation of SGD, with the same order of convergence; the source states that the first-order equation's weak error constant is empirically lower at the same order, and leaves the analytic estimate of the constant to the Itô–Taylor expansion, beyond the scope of the paper.

![[The gradient flow is also a first-order weak approximation of SGD]]

## Evidence and limits

**What was measured.** The source of the approximation verifies it on its own examples: the predicted mean, variance and transition step of the one-dimensional quadratic against 5000 runs of SGD at $\eta=5\times10^{-3}$ (Figure 1), and the moments of the SGD iterates against the equation and its asymptotic expansion on a two-dimensional objective with a complex landscape at $\eta=10^{-4}$ (Figure 2), with the moments averaged over $10^3$ runs ([[li2017stochastic]], Section 3). It also observes the order of the weak error: the weak error of the order-one and order-two equations decreases like $\eta^\alpha$ over $10^{12}$ sample paths, including on an objective that violates the growth condition of Theorem 1 (Figure 7, Remark 5). The stationary covariance of constant SGD near a minimum is checked against the empirical covariance of linear and logistic regression on three datasets, with the prediction of the Lyapunov equation matching ([[mandt2017stochastic]], Section 7.1, Figures 1 and 2).

**The result is local in time.** The theorem bounds the weak error over a fixed interval, with a constant that may depend on the terminal time. The source says explicitly that it does not prove the approximation for a fixed learning rate and an arbitrary time, and that systems can be constructed in which both the equation and its asymptotic expansion fail at a large enough time ([[li2017stochastic]], Remark 3). The approximation is not a convergence result: it says nothing about the endpoint of a long run, and the stationary results are derived from the equation, not proved for the iteration.

**The learning rate must be small.** The theorem requires $0<\eta<1$, and the error is a power of the learning rate, so the correction is meaningful only when the learning rate is small. The source never relates the condition to the sharpness of the objective; the threshold $2/\eta$ above which full-batch gradient descent oscillates is the subject of [[Edge of stability]], and this wiki's small-learning-rate condition is what excludes that regime.

**The objective must be regular.** Lipschitz gradients, derivatives to order seven of polynomial growth, gradients of at most linear growth. The source's own numerical example in Figure 7(b) violates the growth condition and still shows the predicted order, but that is an observation from one experiment, not a proof ([[li2017stochastic]], Figure 7 and Remark 5).

**The noise is assumed Gaussian where the stationary results need it.** The Gaussian form of the gradient noise is the central limit theorem applied to a sum of independent contributions, and the source states it as an assumption ([[mandt2017stochastic]], Assumption 1). [[Heavy-tailed gradient noise]] records measurements of trained networks in which the tails are far heavier than a Gaussian's; the equation has Gaussian noise by construction and does not model that regime. The two sources take different positions on the noise of the iteration: [[li2017stochastic]]'s approximation theorem states no distributional assumption on the gradient noise at all — its conditions are on the objective and its per-example losses, and the noise enters the equation only through its covariance — while [[mandt2017stochastic]] assumes it (Assumption 1), and its stationary results rely on that. The comparison between the two is this wiki's; neither source discusses the other.

**The near-minimum results describe a neighbourhood.** The constant covariance and the quadratic loss are approximations around a minimum. The source says its assumptions are often violated in the early search phase, where the iterates are far from a minimum, and that it has nothing general to say there ([[mandt2017stochastic]], Section 3.2). The picture of a whole run as a search, a directed descent and a stationary sampling is the source's qualitative discussion of its own assumptions, not a result that covers the search.

**Nothing here is about generalization.** The statements are about the distribution of the parameters, not of the function the model computes; the Bayesian reading compares the stationary distribution with a posterior and does not say that the posterior predicts.

## Relation to other ideas

- [[Stochastic differential equation approximations of SGD]] is the framework page: the same equations, their conditions and their applications, in the order the framework page gives. This page is the concept behind it, and the two are meant to be read together.
- [[SGD noise]] is the object the equation's noise term models: the scale and covariance of the minibatch gradient noise, of which the [[gradient noise covariance]] is the covariance and the [[noise scale of the SGD trajectory]] the variance of the noise term of the equation.
- [[Heavy-tailed gradient noise]] is the evidence against the Gaussian form that the stationary results assume; [[li2017stochastic]]'s approximation theorem does not assume the minibatch noise is Gaussian, its noise entering the equation only through the covariance, but neither source says what happens to the approximation under heavy tails; that reading is this wiki's.
- [[Edge of stability]] is the regime in which full-batch gradient descent's sharpness reaches the threshold $2/\eta$ and oscillates; the small-learning-rate condition of the theorem is what excludes it, and the equation is not valid there. Neither source mentions the edge of stability; the link is this wiki's own.
- [[Implicit regularization of SGD]] uses the stationary covariance to compare minima of different widths; the isotropic case of the Lyapunov equation, with covariance $\eta/(2B)$ when the Fisher information equals the Hessian, is the computation there, which [[jastrzebski2018three]] derives and [[mandt2017stochastic]] states under its Assumption 5.
- [[SGD as a Bayesian sampler]] is the hypothesis that the stationary distribution of SGD is a posterior; the KL-optimal constant learning rate of [[The KL-optimal constant learning rate is set by the trace of the noise covariance]] is the learning rate that, within the quadratic approximation, makes the stationary distribution closest to the posterior, and the Bayesian-sampler page reads it as a quantitative support for the hypothesis.
- [[Backward error analysis of gradient descent]] is the deterministic counterpart of the modified equation: the source calls its own equations a stochastic parallel of the method of modified equations of numerical analysis. That its second-order equation carries the same order-$\eta$ drift correction as the modified equation of gradient descent, with the gradient noise added, is this wiki's reading of the two; neither source makes the comparison.
- [[Mean-field limit]] and [[Dynamical mean-field theory]] are limits in which a size of the model or of the data grows; the SDE approximation is a small-learning-rate limit at a fixed width and sample, and the two are not the same statement. Neither source compares the two; the contrast is this wiki's reading of the two settings.
- [[Stochastic gradient Langevin dynamics]] is the algorithm the same equation describes when the noise is injected deliberately: the source analyses its constant-rate version and finds that for a non-zero learning rate the posterior covariance is overestimated, the correction terms being positive ([[mandt2017stochastic]], Section 5.1).