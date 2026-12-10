---
type: concept
summary: A converging Wasserstein gradient flow of the mean-field limit of a two-layer network reaches a global minimizer under homogeneity and a separating initialization, or a free-energy minimizer under noise.
home: "[[Optimization]]"
prerequisites: ["[[Mean-field limit]]", "[[Wasserstein gradient flow]]"]
frameworks: ["[[Mean-field limit]]", "[[Optimal transport and Wasserstein gradient flows]]"]
models: ["[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In the mean-field limit the training of a two-layer network is a Wasserstein gradient flow over distributions of neurons, and a flow that converges reaches a global minimizer of the risk when the parameterization is homogeneous and the initial distribution separates two level sets, or the minimizer of a regularized free energy when noise is added.

The **mean-field regime** is the scaling in which the width of a two-layer network grows and the output of each neuron is weighted by the inverse of the width, so that the network becomes a distribution of neurons and training becomes a curve in the space of distributions ([[Mean-field limit]]). This page is about the long-time behaviour of that curve: whether it reaches the least risk that the distribution can attain. The question is about the limit and not about a finite network. The objective of a finite network is not convex in its parameters, while the limit turns it into a convex functional of the distribution ([[The mean-field risk is convex in the distribution of neurons]]). Two arguments close the gap between that convexity and convergence. Chizat and Bach use the homogeneity of the parameterization and a condition on the initial distribution, and prove that a flow that converges converges to a global minimizer ([[chizat2018global]], Theorems 3.3 and 3.5). Mei, Montanari and Nguyen use noise, and prove that noisy SGD reaches the minimizer of a regularized free energy ([[mei2018mean]], Theorems 4 and 5).

## Intuition

A two-layer network computes the average of its neurons' outputs, so it depends on its parameters only through the empirical distribution of the neurons. In the limit the state is a probability distribution $\rho$ over the parameter space of one neuron, and training is a curve $t\mapsto\rho_t$ ([[mei2018mean]], Section 1.1). The population risk becomes a functional $R(\rho)$, and it is convex in $\rho$: the interaction between two neurons is the kernel $U(\theta,\theta')=\mathbb{E}[\upsilon(x;\theta)\upsilon(x;\theta')]$, which is positive semidefinite ([[The mean-field risk is convex in the distribution of neurons]]).

Convexity in the distribution is not convexity in the geometry of the flow. The curve is a gradient flow in the Wasserstein metric ([[Wasserstein gradient flow]]), and that metric moves mass continuously: if the support of $\rho$ has two components, the mass in each stays in it. A decrease of $R$ that would need mass moved from one component to the other therefore cannot happen, and the flow can stop at a distribution that is not a minimizer ([[mei2018mean]], Section 1.1). The two conditions differ by an inequality: a distribution is stationary when its first variation vanishes on its support, and it minimizes the measure-valued objective $F$ when in addition the first variation is nonnegative everywhere ([[chizat2018global]], Section 3 and Proposition 3.1). [[A fixed point of the mean-field dynamics has a vanishing potential gradient on its support]] is the first of these two facts for the two-layer dynamics.

Homogeneity is what lets the flow escape the extra stationary points. In the 2-homogeneous case the radial component of the velocity of a particle is proportional to its distance from the origin and points outward in a direction where the potential is negative, so the source bounds it below by $r\eta$ and finds that the norm of such a particle grows at least like $\mathrm{e}^{\eta t}$: mass in that direction leaves every bounded set ([[chizat2018global]], Proposition C.1). A flow that converges cannot have a limit at which the potential is negative on a set that carries mass. The separating initialization puts mass in every direction of the parameter space, and the source proves that the flow preserves the separation ([[chizat2018global]], Lemma C.10). With a particle in every direction, no non-optimal distribution can be the limit.

Noise supplies a second mechanism. With a diffusion term the flow is a gradient flow of a free energy that adds the entropy of the distribution to the risk, which penalizes distributions that are far from uniform. The free energy has a unique minimizer, and the flow converges to it ([[mei2018mean]], Theorems 4 and 5).

## The smallest model that shows it

The mechanism can be seen in a single position. Take the partially 1-homogeneous case of the source: the parameter of a particle is an output weight $c$ and a position $\theta$, the feature map is $c\,\psi(\theta)$, and the regularizer is $|c|\,\tilde V(\theta)$. Suppose that at a distribution $\rho$ the potential $F'(\rho)$ is negative at a position that carries mass. The velocity of the output weight there is then bounded below by a positive constant, so the weights of those particles grow at least linearly in time and the distribution leaves every bounded set: the flow cannot converge to $\rho$ ([[chizat2018global]], Proposition C.4). A stationary distribution has $F'(\rho)$ equal to zero on its support, and a minimizer has $F'(\rho)$ nonnegative everywhere ([[chizat2018global]], Proposition 3.1).

A network example in which global convergence is proved from end to end is the classification of two isotropic Gaussians. The data have the same mean and different covariances, so no linear classifier separates them, and the network has one hidden layer with a monotone piecewise linear activation and no output weight. Because the data are invariant under rotations, the distribution of the neurons stays spherically symmetric, and the dynamics reduce to a one-dimensional equation ([[mei2018mean]], Section 2.1). In the limit of infinite input dimension the source proves that the risk of this dynamics converges to its infimum from any initial distribution of the norm with a bounded density and a limiting risk below one ([[mei2018mean]], Section 8.3, Theorem 10), and that one-pass SGD on the finite network reaches a risk within any accuracy of the best risk of the network, with a width proportional to the dimension and a number of steps linear in the dimension ([[mei2018mean]], Theorem 1; [[SGD trains a two-layer network to classify isotropic Gaussians]]).

## Formal statement

The statements below are the two sides of the question: where the flow can stop, and when it cannot stop anywhere except at a global minimizer.

![[A fixed point of the mean-field dynamics has a vanishing potential gradient on its support]]

The characterization says nothing about convergence. The next statement is the global convergence theorem of [[chizat2018global]] in its 2-homogeneous form, which covers a single-hidden-layer network with a rectifier-like unit after a differentiable reparameterization.

![[A separating particle gradient flow converges to a global minimizer]]

The partially 1-homogeneous form of the same theorem covers a bounded activation. It is stated for the measure-valued problem, and its application to a sigmoid network is the statement after it.

![[A separating Wasserstein gradient flow of a partially one-homogeneous model converges to a global minimizer]]

![[A separating particle gradient flow of a sigmoid network converges to a global minimizer]]

## Evidence and limits

The noiseless theorems assume the convergence that they do not prove, and they give no rate. The source writes that a gradient flow that does not converge is "an unexpected (in some sense adversarial) behavior", and that it could not exclude this possibility under interesting assumptions ([[chizat2018global]], Section 3.2). The results are therefore a consistency principle for the method, not a guarantee for a particular run.

Noise removes the assumption, at the price of a different limit. The diffusion equation has a unique fixed point, it is the minimizer of the free energy, and the source proves that the flow converges to it; the minimizer's risk exceeds the best risk of the finite network by at most a constant times the parameter dimension over the inverse temperature ([[mei2018mean]], Theorem 4). Noisy SGD reaches that risk within any accuracy with a number of steps that is independent of the width ([[mei2018mean]], Theorem 5). That number may still grow exponentially with the dimension: the source writes that its proof suggests a time of order $\mathrm{e}^{O(D)}$ in general, and that examples with a time of order one and examples with a time of order $\mathrm{e}^{\Theta(D)}$ both exist ([[mei2018mean]], Section 3.1).

![[Noisy SGD converges to the regularized risk minimizer in the mean-field limit]]

A formal derivation under a different set of assumptions, among them that the target is representable by the network ([[rotskoff2022trainability]], Assumption 2.4), reaches a similar conclusion. For a one-hidden-layer network on the population square loss, Rotskoff and Vanden-Eijnden argue that if the limiting distribution converges then the limiting function reaches the target, and they quantify the fluctuations of the empirical distribution around the limit as of order one over the square root of the width ([[Gradient descent in the mean-field limit reaches the target]]; [[rotskoff2022trainability]], Propositions 3.5, 3.7 and 3.9). Their derivation is formal, and it too assumes that the limit exists.

The numerical evidence of the source is that the asymptotic regime is already visible with a modest number of particles. For sparse deconvolution it reports failure to find a minimizer with 6 particles and success with 10 and 100, where the target has 5 spikes; for a rectifier network it reports failure with 5 particles and success with 10 and 100, where the target has 4 neurons ([[chizat2018global]], Figures 1 and 2). For the sparse deconvolution, rectifier and sigmoid problems it compares the number of particles needed with the number needed by a convex minimization on a fixed grid, where the target has 5 spikes in the first panel and 20 neurons in the other two ([[chizat2018global]], Figure 3). That is an observation about the experiments of the paper, not a rate.

What the statements do not cover:

- **The initialization.** The separation condition can be met only in the many-particle limit, so the theorems describe an idealization of a finite network ([[chizat2018global]], Section 3.2).
- **The rectifier.** The differential of a rectifier unit has discontinuities, which prevents the gradient flow from being defined even for finitely many particles. The source proves the 2-homogeneous statement for a differentiable reparameterization of the same function class instead ([[chizat2018global]], Section 4.2 and Proposition 4.3).
- **The population risk.** Mei et al. train on the population risk with one-pass SGD, and Chizat and Bach on the exact risk of the data distribution. A finite training set used for several epochs is a different object.
- **Depth.** The Wasserstein gradient flow is a two-layer construction. For multilayer networks the limit is a system of ordinary differential equations ([[The mean-field limit tracks a multilayer network trained by SGD]]), and the global convergence results of this page are not stated for it.
- **The kernel regime.** None of these statements is about the lazy scaling, in which the network stays close to its linearization and the features barely move ([[chizat2019lazy]], Section 1.2). The mean-field theorems say nothing about that regime.

## Relation to other ideas

The flow studied here is the long-time behaviour of the object of [[Mean-field limit]]: that page defines the limit and states that the empirical distribution of the neurons converges to the Wasserstein gradient flow ([[chizat2018global]], Theorem 2.6), and this page asks where the flow goes. The two-layer network is the model system of both ([[Two-layer network]]).

The same question has a different answer in the other infinite-width limit. In the kernel regime the model is replaced by its linearization at initialization, and gradient descent on that linear model converges linearly to a global minimizer when the loss is strongly convex ([[chizat2019lazy]], Section 1.1). That regime is the subject of [[Global convergence in the kernel regime]]. The choice between the two regimes is the choice of the output scale: the critical scaling in which the output is weighted by the inverse of the width gives the mean-field limit, and a scaling for which the width times the output scale diverges gives the lazy regime ([[chizat2019lazy]], Section 1.2). [[Lazy and rich regimes]] sets the two side by side.

The question of a stationary point that is not a minimizer is the one that [[Spurious local minima]] asks for a finite network. The source characterizes the minimizers of the measure-valued objective as the distributions whose first variation is nonnegative everywhere and vanishes on the support, while a stationary distribution only needs the first variation to vanish on its support ([[chizat2018global]], Proposition 3.1). The homogeneity of the parameterization and the separation of the initial support are the two conditions that the source adds to rule out the stationary distributions that are not minimizers ([[chizat2018global]], Section 3.1).

The geometry of the flow is the subject of [[Optimal transport and Wasserstein gradient flows]]: the Wasserstein distance is the metric in which the risk is a gradient flow, and its velocity field is a minimal-norm subgradient of the first variation of the risk ([[chizat2018global]], Definition 2.4).
