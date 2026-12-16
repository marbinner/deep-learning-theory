---
type: architecture
summary: "Fitting the residual of a differential equation: why training is hard, and the analyses by kernel and by spectrum."
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> Training a physics-informed neural network is fitting the residual of a differential equation at sampled points, and the analyses that exist say the difficulty is set by the problem itself: [[wang2022when]] show that in the infinite-width limit the residual block of the neural tangent kernel converges faster than the data block, which the source reads as one of the key reasons PINNs fail to train, [[liu2024preconditioning]] show that the relative condition number of the boundary value problem is the factor that turns the loss into the prediction error and that no algorithm changes it, and [[xu2024convergence]] prove that implicit gradient descent on an overparameterized two-layer network converges at a linear rate with a free learning rate.

**Physics-informed neural networks** train a network to solve a differential equation: the training data are sample points, the loss is the residual of the equation evaluated at the interior points plus the mismatch with the initial and boundary data at the data points, and the differential equation enters only through the loss. [[raissi2017physics]] introduced the method as data-driven solutions of nonlinear partial differential equations, and trained the network by minimizing the mean squared error of the data and of the residual at collocation points ([[raissi2017physics]], Section 3). What matters for the theory is what the loss is made of: the residual carries the derivatives of the network, so the kernel of the problem is not the kernel of the network alone, and the residual loss couples the equation to the data at the sampled points. The rest of this page states the architecture, the assumptions its analyses make, the results that exist for it and what remains open.

## Definition

The architecture is the loss and the object its training dynamics are written in, each a note of its own:

- The training objective, the residual loss of the equation:

![[The residual loss of a physics-informed neural network]]

- The kernel that drives its gradient flow, the block matrix of the inner products of the parameter gradients of the output and of the residual:

![[The neural tangent kernel of a physics-informed neural network]]

- The quantity that bounds the error of the problem, its relative condition number:

![[The relative condition number of a boundary value problem solved by a physics-informed neural network]]

- The quantity that measures how fast the training error of a kernel flow decays on average:

![[Average convergence rate of a kernel matrix]]

The network is a fully connected feed-forward network with smooth activation, and the analyses of the infinite-width limit state it under the [[NTK parameterization]] and the [[Width to infinity with the learning rate to zero]], with the width written $m$.

## What its structure assumes

The architecture makes four commitments that the results below inherit.

- **The equation enters through the loss alone.** The differential equation is not a constraint the network satisfies exactly; the loss penalizes its residual at sampled points, so the solution of the equation is approximated only in the limit of a vanishing loss. [[raissi2017physics]] state the loss as the sum of the mean squared error of the data and of the residual at the collocation points, and its Sections 2 and 3 define all of it.
- **The residual carries the derivatives of the network.** The gradient of the loss involves the derivatives of the network through the differential operator, so the [[The residual loss of a physics-informed neural network|kernel]] has a block of the gradients of the residual, which is not the kernel of the regression problem the network's outputs would define ([[wang2022when]], Lemma 3.1). This is where the failure of training that the results below describe comes from.
- **The problem is approximated by the network class.** The error analyses assume the network class can approximate any continuous function on the domain of the problem arbitrarily well, and that the inverse operator of the problem is locally Lipschitz, so a small change in the data moves the solution by a bounded factor ([[liu2024preconditioning]], Theorem 3.3 and Assumption A.5).
- **The limits are taken in the infinite width.** The kernel results are proved for [[Width to infinity with the learning rate to zero|the width tending to infinity with the learning rate tending to zero]] and trained by gradient flow, not for a finite network with minibatches and adaptive optimizers ([[wang2022when]], Section 8).

## Theory specific to it

**The kernel of the problem, and why the training fails.** [[wang2022when]] derive the kernel of a physics-informed neural network and prove that in the infinite-width limit it converges to a deterministic kernel and stays near it during training, on the one-dimensional Poisson model problem under [[Activation with four bounded derivatives]] and [[Bounded parameters, residuals and integrals along the training path of a physics-informed neural network]].

![[The neural tangent kernel of a physics-informed neural network stays constant during training in the infinite-width limit]]

The constant kernel turns the evolution of the error into a linear system, so each component of the training error decays at a rate set by its eigenvalue of the limiting kernel, and the eigenvalues of the residual block are much greater than those of the data block: the residual of the equation converges much faster than the boundary data is fitted, which the source reads as one of the key reasons PINNs fail to train, and the eigenvalues decay rapidly with frequency, so the network suffers from [[Spectral bias]] too.

![[Each component of the training error of a physics-informed neural network decays at a rate set by its eigenvalue of the limiting kernel]]

**The condition number of the problem.** [[liu2024preconditioning]] define the relative condition number of the boundary value problem and prove that the relative error of the prediction is at most the condition number times the relative loss, up to a function that vanishes with the loss, and that the average convergence rate of the kernel grows as the condition number shrinks: the difficulty is a property of the problem, and an algorithmic improvement cannot substantially mitigate it unless the problem is reformulated ([[liu2024preconditioning]], Corollary 3.6, Theorem 3.9 and Remark 3.4).

![[The condition number of the problem controls the error and the convergence rate of the physics-informed neural network]]

**The convergence of a finite, overparameterized network.** [[xu2024convergence]] prove that implicit gradient descent on an overparameterized two-layer physics-informed neural network with [[Activation smooth, analytic and not a polynomial, with bounded Lipschitz derivatives up to the third order]] converges to a globally optimal solution at a linear rate with probability at least $1 - \delta$, with a free learning rate: no stability ceiling binds, in contrast to the explicit gradient descent of the literature.

![[Implicit gradient descent on an overparameterized two-layer physics-informed neural network converges linearly with a free learning rate]]

The rate depends on the width requirement [[Overparameterized width of a two-layer physics-informed neural network]], which the source's Remark 3.14 notes is polynomial in the dimension and in the logarithm of the sample size over the failure probability, against the polynomial-in-the-sample-size requirement of the gradient-descent analyses for both regression and physics-informed neural networks.

## Open questions

- **What happens beyond one hidden layer and linear equations?** [[wang2022when]] leave open whether the kernel theory extends to fully connected networks with multiple hidden layers, to nonlinear equations and to architectures such as convolutional and residual networks, and to which extent those suffer from [[Spectral bias]] or show similar discrepancies in their convergence rate (its Section 8).
- **What about inverse problems?** The source's Section 8 notes that PINNs perform much better for inverse problems than for the forward problems its theory treats, and asks whether the current theory can be extended to analyze inverse problems and explain why they suit PINNs better.
- **What about adaptive optimizers?** The kernel theory treats gradient flow and gradient descent; [[wang2022when]] (Section 8) ask how the training dynamics and the kernel evolve under gradient descent with momentum, such as Adam, and note that reweighting the loss cannot change the distribution of the eigenvalues of the kernel, so it cannot directly resolve [[Spectral bias]].
- **What removes the dimension dependence of the width?** [[xu2024convergence]] prove convergence with a width requirement that is polynomial in the dimension, and its Remark 3.14 notes that a rescaled initialization may eliminate the dependence; whether it does so in general is open, and whether the width requirement can be weakened at all is not answered by the source.
- **What reformulates the problem so that it is well-conditioned?** [[liu2024preconditioning]] prove that the condition number is a property of the problem, independent of the algorithm, and that algorithmic enhancements may not substantially mitigate the pathology unless the problem is reformulated (Remark 3.4); which reformulations of which problems make the condition number finite and small is open, and the source's own preconditioner is an experiment, not a theory for general problems.