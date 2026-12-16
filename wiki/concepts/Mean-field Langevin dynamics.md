---
type: concept
summary: "Noisy gradient descent on a wide two-layer network as a flow on distributions with an entropy term, for which convergence can be made quantitative."
home: "[[Training dynamics]]"
prerequisites: ["[[Langevin dynamics]]", "[[Mean-field limit]]"]
frameworks: ["[[Mean-field limit]]"]
models: ["[[Two-layer network]]"]
explains: []
status: established
review: draft
---

> [!claim]
> The mean-field Langevin dynamics is noisy gradient descent on the distribution of the parameters of an infinitely wide network: a stochastic differential equation whose drift is the gradient of the risk in the distribution and whose noise strength is the weight of the entropy term, for which the entropy-regularized objective decreases exponentially in continuous time and up to a step-size error in discrete time.

> [!notation]
> - $M$ — the number of neurons of the two-layer network: the width whose infinite limit the dynamics describes.
> - $r$ — the index of a neuron, running from $1$ to $M$.
> - $h$ — the output of one neuron as a function of its parameters and of the input; $h_\Theta$ the output of the whole network, $h_q$ the output of the mean-field network against the density $q$.
> - $N$ — the number of particles of the discretized dynamics, as in [[suzuki2023convergence]].
> - $\mathcal{P}$ — the space of probability densities on the parameter space on which the dynamics is stated: densities with a well-defined entropy and second moment ([[nitanda2022convex]], Section 1.1); the source writes it `\mathcal{P}`.
> - $V$ — the potential of the standard Langevin dynamics in the reduction of [[suzuki2023convergence]], Section 2: when the risk is a linear functional $F(\mu)=\int V(x)\,\mathrm{d}\mu(x)$, the dynamics reduces to the Langevin dynamics of $V$, sampling from $\mu \propto \exp(-V/\lambda)$; the source writes it `V`.

**The mean-field Langevin dynamics** is the stochastic differential equation that moves the distribution of the parameters of a wide network against the gradient of its risk, with Gaussian noise whose strength sets an entropy penalty on the distribution. It is the noisy variant of the mean-field limit of the per-parameter gradient step of a two-layer network. The noise is not a nuisance but the point: it turns the gradient flow of the risk into the gradient flow of the risk plus an entropy term, and the entropy-regularized objective is convex in the distribution because the risk is ([[nitanda2022convex]], Section 2.1; [[suzuki2023convergence]], Section 2). The dynamics is a [[Wasserstein gradient flow]] of the entropy-regularized objective in the space of distributions ([[suzuki2023convergence]], Eq. (5)); the source that names the dynamics writes its nonlinear Fokker–Planck equation with the proximal Gibbs distribution of the current density inside a logarithm, and its convergence rate is the harder to establish for the nonlinear equation ([[nitanda2022convex]], Section 1.2).

## Intuition

A two-layer network of $M$ neurons computes the average of $M$ ridge functions, each of one neuron's parameters; as $M$ grows the network becomes the expectation of a single neuron's output against the distribution $q$ of its parameters, and training becomes an optimization over probability distributions rather than over vectors ([[nitanda2022convex]], Eq. (1); [[Mean-field limit (definition)]]). The source identifies the dynamics this way: the functional derivative of the risk is the mean-field limit of the per-parameter gradient step of the finite network, and the discrete dynamics is the noisy variant of that mean-field limit of gradient descent ([[nitanda2022convex]], Section 2.3). The distribution the dynamics moves is the object being optimized, and the noise of strength $\sqrt{2\lambda}$ makes the dynamics the gradient flow of $F(q) + \lambda\,\mathbb{E}_q[\log q]$ rather than of $F(q)$ alone; the convexity of the risk makes the entropy-regularized objective convex in the distribution, so that a stationary point is a global minimum.

The dynamics is the mean-field counterpart of the [[Overdamped Langevin diffusion|overdamped Langevin diffusion]] of a single parameter: where the diffusion of one parameter follows the gradient of a potential, the dynamics of the distribution follows the gradient of the risk evaluated at the distribution itself, and the two agree when the risk is linear in the density, in which case the dynamics reduces to the standard Langevin dynamics of the potential ([[suzuki2023convergence]], Section 2, "Reduction to standard Langevin dynamics"). The nonlinearity of the two-layer risk — the drift depends on the distribution of the parameters, not only on the parameter — is what makes the Fokker–Planck equation of the dynamics nonlinear and its analysis harder than the linear case ([[nitanda2022convex]], Section 1.2).

## The smallest model that shows it

The smallest model is a two-layer network with one hidden layer of $M$ neurons, each with parameters $\theta_r \in \mathbb{R}^d$, computing $h_\Theta(x) = \frac{1}{M}\sum_r h_{\theta_r}(x)$, trained on a convex loss with a convex regularizer $r$ of strength $\lambda'$, of which the $\ell_2$ penalty $r(\theta) = \lVert\theta\rVert_2^2$ is the example the source verifies, and, in the mean-field limit, an entropy penalty $\lambda\,\mathbb{E}_q[\log q]$ on the parameter distribution ([[nitanda2022convex]], Eq. (11) and Section 2.3). As $M \to \infty$ the network becomes $h_q(x) = \mathbb{E}_q[h_\theta(x)]$, and the training problem becomes the minimization of the entropy-regularized objective over densities $q$ ([[nitanda2022convex]], Eq. (4) and Section 2.3). The dynamics that solves it is the stochastic differential equation above, and its discretization with step size $\eta$ is noisy gradient descent on the parameters: each step moves against the gradient of the risk at the current distribution and adds Gaussian noise of variance $2\lambda\eta$ ([[nitanda2022convex]], Eq. (10)).

The source verifies its assumptions for exactly this model: a two-layer network with bounded neurons, a smooth convex loss with bounded derivative and an $\ell_2$ penalty has a convex risk in the density, and its proximal Gibbs distributions satisfy a log-Sobolev inequality uniformly over densities, with a constant that the source bounds exponentially in the inverse entropy weight ([[nitanda2022convex]], Section 2.3, "Verification of assumptions"; Appendix A.1). The dynamics then converges from any starting density in the space $\mathcal{P}$ of densities with a well-defined entropy and second moment, under the assumptions the theorems state, at a rate set by the log-Sobolev constant and the entropy weight alone.

## Formal statement

The dynamics itself is the procedure below: a stochastic differential equation whose drift is the gradient of the risk in the distribution, whose noise strength is the entropy weight, and whose discretization is noisy gradient descent on the parameters of the network.

![[Mean-field Langevin dynamics (definition)]]

The object the analysis is built around is the proximal Gibbs distribution of the current density: the Gibbs distribution whose potential is the negative gradient of the risk, rescaled by the entropy weight. The dynamics relaxes toward it, and the nonlinear Fokker–Planck equation of the dynamics is written with its ratio inside a logarithm.

![[Proximal Gibbs distribution (definition)]]

The two conditions the convergence rests on: the risk is convex in the density, with a smooth functional derivative of at most quadratic growth, and every proximal Gibbs distribution satisfies a log-Sobolev inequality with a constant that does not depend on the density.

![[The functional is convex]]

![[The proximal Gibbs distributions satisfy a log-Sobolev inequality]]

The three results. In continuous time the entropy-regularized objective decreases exponentially, at rate twice the log-Sobolev constant times the entropy weight, from any starting density.

![[The mean-field Langevin dynamics decreases the entropy-regularized objective at an exponential rate]]

In discrete time, with step size $\eta$, the dynamics converges exponentially in the number of steps to within a floor set by the discretization: the drift variation within one step, over twice the log-Sobolev constant times the entropy weight.

![[The discrete-time mean-field Langevin dynamics converges up to a step-size error]]

For the regularized empirical risk of a mean-field network, the duality gap between a density and its dual variable is exactly the entropy weight times the KL divergence to its proximal Gibbs distribution, and along the dynamics this gap closes exponentially: the dynamics solves the dual problem as well as the primal.

![[The mean-field Langevin dynamics closes the duality gap of empirical risk minimization]]

## Evidence and limits

The three results are theorems, proved in the sources named above, and the assumptions are verified for the two-layer mean-field networks the sources introduce: a smooth convex loss with bounded derivative, bounded neurons, a quadratic regularizer, and a log-Sobolev inequality whose constant the source bounds exponentially in the inverse entropy weight ([[nitanda2022convex]], Section 2.3 and Appendix A.1; [[suzuki2023convergence]], Theorem 1). What the results do not say:

- **The rate depends on the log-Sobolev constant, which is only bounded, not computed.** The source verifies the inequality for two-layer networks and bounds its constant exponentially in $1/\lambda$; a smaller entropy weight makes the bound worse, and the source notes that the exponential dependence may be unavoidable in the most general setting ([[nitanda2022convex]], Appendix A.1 and Conclusion).
- **The discrete-time result has a floor.** The dynamics converges to within $\delta_\eta / (2\alpha\lambda)$, not to the optimum: the step size trades the floor against the rate per step, and the source's bound is the one the discretization pays, not one the continuous dynamics pays ([[nitanda2022convex]], Theorem 2).
- **The results are about the mean-field limit.** The dynamics is the limit of noisy gradient descent on an infinitely wide network; the finite-width network trained by noisy gradient descent is not what the theorems describe, and the source does not bound the width at which the limit is a good approximation. [[suzuki2023convergence]] does bound the finite-particle error: its Theorem 2 gives the one-step contraction of the discretized particle system, with an error term in the number of particles $N$, its Theorem 3 turns it into an iteration complexity for stochastic gradient, and its Theorem 4 into one for the variance-reduced variant.
- **The duality-gap identity is exact, the convergence needs the setting.** The identity $\lambda\,\operatorname{KL}(q\,\lVert\,s_q)$ for the duality gap needs only convexity and differentiability of the loss; the statement that the gap closes exponentially along the dynamics is stated under the assumptions Theorem 1 is proved under — the convex functional and the uniform log-Sobolev inequality, which Section 2.3 verifies for the two-layer network with a smooth loss with bounded derivative, bounded neurons and a quadratic regularizer ([[nitanda2022convex]], Theorem 3 and Corollary 3).

## Relation to other ideas

The dynamics is the mean-field limit of the [[Langevin dynamics|Langevin dynamics]]: where the [[Overdamped Langevin diffusion|overdamped Langevin diffusion]] moves one parameter vector against the gradient of a potential, the mean-field Langevin dynamics moves the distribution of the parameters against the gradient of the risk in the distribution; when the risk is linear in the density the dynamics reduces to the standard Langevin dynamics of the potential, sampling from $\mu \propto \exp(-V/\lambda)$ ([[suzuki2023convergence]], Section 2). The source that names the dynamics writes its nonlinear Fokker–Planck equation, which is more difficult to analyse than the linear case ([[nitanda2022convex]], Section 1.2). The [[Mean-field limit|mean-field limit]] is the framework in which a two-layer network becomes a distribution of neurons and its training becomes an optimization over the space of probability distributions ([[nitanda2022convex]], Section 2).

The entropy term is what separates it from the [[Wasserstein gradient flow|gradient flow]] of the risk alone: the dynamics is the gradient flow of the entropy-regularized objective, and the risk's convexity makes that objective convex in the distribution. At the optimum the minimizer is its own proximal Gibbs distribution, the source's equation (15): $q_\star = s_{q_\star}$, so $q_\star \propto \exp(-\lambda^{-1}\,\delta F(q_\star)/\delta q)$; the proximal Gibbs distribution $s_q$ is defined at every density, by the potential that is the negative functional derivative of the risk at $q$ ([[nitanda2022convex]], Definition 1).

The duality-gap result reads as a min-max problem over the network and its dual variables: the regularized empirical risk of a mean-field network has a dual problem over one variable per training sample, and the dynamics solves both problems in the sense the source states — the primal objective $\mathrm{R}(q_t)$ converges to its optimum and the dual objective $\mathrm{D}(g_{q_t})$ converges to its optimum as well; the gap between them is the KL divergence $\lambda\,\operatorname{KL}(q_t\,\lVert\,s_{q_t})$ to the proximal Gibbs distribution, which is also the quantity the convergence rate bounds ([[nitanda2022convex]], Theorem 3, Corollary 3 and the discussion after it). The same dynamics, in a two-player zero-sum game, reaches an approximate Nash equilibrium when it converges ([[Mean-field Langevin dynamics reach an approximate Nash equilibrium when they converge]], which cites domingoenrich2020mean).