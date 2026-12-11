---
type: foundation
summary: "Gradient descent with Gaussian noise, whose continuous-time limit leaves the Gibbs distribution invariant."
home: "[[Foundations]]"
prerequisites: ["[[Gradient descent]]", "[[Stochastic gradient descent]]", "[[Stochastic calculus basics]]"]
review: draft
---

> [!claim]
> Langevin dynamics is gradient descent with Gaussian noise. In continuous time it leaves the Gibbs distribution invariant, the density proportional to $\exp(-\beta\mathcal{L}(\theta))$ at inverse temperature $\beta$; the discrete algorithm samples from that distribution only approximately, with a bias that vanishes as the step size goes to zero.

**Langevin dynamics** is the family of processes and algorithms that combine a descent step along the gradient of a training objective with a Gaussian random step. The continuous-time process is the [[Overdamped Langevin diffusion|overdamped Langevin diffusion]], and the algorithm is its [[Unadjusted Langevin algorithm|Euler discretization]], with the minibatch version called [[Stochastic gradient Langevin dynamics|stochastic gradient Langevin dynamics]]. The noise is not an accident of the optimizer: it makes the [[Gibbs distribution]] the stationary law of the parameters. A run that has mixed therefore samples parameters in proportion to $\exp(-\beta\mathcal{L}(\theta))$, rather than converging to one minimizer. This is the distribution that the stationary-distribution argument on [[SGD as a Bayesian sampler]] is about, and its temperature is the one that [[Implicit regularization of SGD]] relates to the ratio of the learning rate to the batch size.

The name comes from the physics of a particle in a bath. The Langevin equation adds a friction force and a Gaussian random force to the equation of motion, with the strength of the noise tied to the friction ([[cugliandolo2025introduction]], Section 3.1.1). The equation on this page is the overdamped case, in which the inertia of the particle is dropped and only the position remains.

The page states the two facts that the rest of the wiki uses: the Gibbs distribution is the stationary distribution of the diffusion, and the discrete algorithm approaches it as the step size goes to zero. It does not derive the rate at which the diffusion mixes in time, and it does not say how many steps the algorithm needs to reach its stationary distribution. Those are separate statements, which the paper notes cited here give under stronger conditions.

## Definition

Four definitions fix the objects, and a fifth names the quantity that measures the gap between the algorithm and the process. The first is the distribution that the dynamics samples.

![[Gibbs distribution]]

The second is the continuous-time process. It is gradient flow with a noise term whose variance is set by the inverse temperature.

![[Overdamped Langevin diffusion]]

The form of the equation is not special to this case. A stochastic differential equation whose drift is written in terms of a positive semidefinite diffusion matrix and a skew-symmetric curl matrix leaves the density proportional to the exponential of the negative potential invariant, and the stationary distribution is unique when the diffusion matrix is positive definite ([[ma2015complete]], Theorem 1). The overdamped Langevin diffusion is the case with no curl term and a diffusion matrix proportional to the identity.

Discretizing the process in time gives the algorithm. Its step is the gradient step of [[Gradient descent (definition)|gradient descent]] with a Gaussian draw added, and the size of the draw is set so that the discrete chain has the same diffusion limit as the process.

![[Unadjusted Langevin algorithm]]

Replacing the gradient by an estimate on a minibatch gives the version that scales to a large training sample. It is the algorithm that [[raginsky2017nonconvex]] analyse under the name SGLD.

![[Stochastic gradient Langevin dynamics]]

The discrepancy between the stationary distribution of the algorithm and that of the process is the quantity that the second fact below bounds.

![[Discretization bias of the Langevin algorithm]]

## Facts used in this wiki

**The Gibbs distribution is stationary.** The continuous-time process leaves the Gibbs distribution invariant, and it is the only invariant distribution under the conditions of the statement. This is why the diffusion, once it has mixed, is a sampler: its state at a large time is a draw from the Gibbs distribution, not a point estimate.

![[The Gibbs distribution is the unique stationary distribution of the overdamped Langevin diffusion]]

The statement is about the process, not about a run of the algorithm. It says nothing about how long mixing takes, and it does not say that a finite-step-size chain has the Gibbs distribution as its stationary law.

**The algorithm is biased at a finite step size.** Discretizing the process can change its stationary distribution. The next statement bounds the change: for an objective with a Lipschitz gradient that grows fast enough at infinity, the stationary distribution of the unadjusted Langevin algorithm is within a constant times the square root of the step size of the Gibbs distribution, in total variation.

![[The stationary distribution of the unadjusted Langevin algorithm is within order square root of the step size of the Gibbs distribution]]

The bias vanishes as the step size goes to zero, so the algorithm is a sampler in the limit of small steps. At a finite step size its stationary distribution need not be the Gibbs distribution, and the statement says how far it can be.

> [!note] What the page does not show
> The two facts are about a fixed objective and a fixed inverse temperature. They do not say how the inverse temperature should be chosen for a network, and they do not say that the Gibbs distribution of a trained network is a Bayesian posterior over functions. The relation between the temperature and the ratio of the learning rate to the batch size is a separate statement about stochastic gradient descent, on [[Implicit regularization of SGD]] and [[SGD as a Bayesian sampler]].

## Where it is used

- [[SGD as a Bayesian sampler]] uses the stationary distribution to argue that constant-step-size SGD samples parameters in proportion to a Gibbs weight, in the quadratic approximation around a minimum.
- [[Implicit regularization of SGD]] uses the Gibbs distribution at a temperature set by the ratio of the learning rate to the batch size to explain the preference for flat minima.
- [[Stochastic differential equation approximations of SGD]] replaces the discrete iteration by a continuous process; the Langevin diffusion is the continuous process with a gradient drift and isotropic Gaussian noise.
- [[Heavy-tailed gradient noise]] records measurements in which the gradient noise of deep networks has power-law tails, outside the Gaussian noise that the Langevin picture assumes.
- [[First-order phase transition at the grokking transition]] is a model in which a one-hidden-layer network is trained to equilibrium by Langevin dynamics, so that the process is a model of training rather than only a sampler.
