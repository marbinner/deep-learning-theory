---
type: hub
aliases: [Frameworks of deep learning theory]
summary: The mathematical toolkits used to analyse neural networks, and what each one can and cannot reach.
symbol: '\vdash'
lists: framework
---

Deep learning theory borrows its methods from statistics, physics, probability and computer science. A framework page explains the method itself: what it assumes, what kind of statement it produces (a worst-case bound, a typical-case formula, an exact limit), and where it stops working.

## Classical learning theory

- [[Statistical learning theory]] — the framework of hypothesis classes, capacity measures and uniform convergence.
- [[Approximation theory]] — classical tools for how well a class of functions approximates a target.
- [[PAC-Bayes bounds]] — bounds for randomized predictors in terms of their distance from a prior, the source of the first non-vacuous bounds for deep networks.
- [[Information-theoretic generalization bounds]] — bounds in terms of the information the learned weights carry about the training set.
- [[Online learning and regret]] — learning against an arbitrary sequence, measured by regret, and the conversion of its guarantees into statistical ones.

## Kernels and infinite-size limits

- [[Kernel methods]] — reproducing kernel Hilbert spaces and kernel ridge regression, the language of the lazy regime.
- [[Infinite-width limits]] — the limits in which networks become exactly solvable, and how they differ from one another.
- [[Neural network Gaussian process]] — the distribution over functions of an infinitely wide network at initialization, in which no features are learned.
- [[Neural tangent kernel]] — the kernel that governs gradient descent on a network in the infinite-width, lazy limit.
- [[Mean-field limit]] — the infinite-width scaling in which features move, with training described as a flow over the distribution of neurons.
- [[Tensor programs]] — a calculus that derives the infinite-width limit of any architecture built from standard operations.
- [[Infinite-depth limits]] — networks as discretized differential equations, and joint limits of depth and width.
- [[Finite-width corrections]] — perturbative expansions in inverse width around the infinite-width limits.

## Statistical physics and high-dimensional probability

- [[Statistical mechanics of learning]] — typical-case analysis of learning with order parameters, teacher-student setups and phase transitions.
- [[Replica method]] — a non-rigorous but remarkably reliable technique for averaging over random data.
- [[Dynamical mean-field theory]] — reducing high-dimensional training dynamics to a self-consistent stochastic process for a single unit.
- [[Random matrix theory]] — spectra of large random matrices, the tool behind exact results for kernels, Hessians and overparameterized regression.
- [[High-dimensional asymptotics]] — the proportional regime in which samples, dimensions and parameters grow together.
- [[Gaussian equivalence]] — a non-linear feature map can be replaced by a matched Gaussian model without changing the asymptotic error.
- [[Approximate message passing]] — iterative algorithms with exact asymptotic characterizations, used both as tools and as benchmarks.
- [[Free probability and random matrices]] — the spectra of products and sums of random matrices in networks.
- [[Cavity method]] — computing the effect of one variable by removing it from the system, the counterpart of the replica method that can be made rigorous more often.
- [[Convex Gaussian min-max theorem]] — a comparison inequality that reduces a high-dimensional estimation problem to a scalar one, a source of exact asymptotics for regularized estimators and max-margin classifiers.
- [[Deterministic equivalents]] — replacing a random resolvent by a deterministic matrix with the same traces, the step that gives formulas for ridge and random-feature regression at finite size.

## Bayesian and description-length views

- [[Bayesian deep learning]] — the marginal likelihood, posterior averaging, and what they explain about generalization.
- [[Singular learning theory]] — Bayesian learning theory for models whose parameters are not identifiable, as in every neural network.
- [[Minimum description length]] — generalization as compression: the best model is the one that describes the data most briefly.

## Computation

- [[Statistical query framework]] — lower bounds for learners that see data only through noisy statistics, which include gradient methods.
- [[Computational-statistical gaps]] — problems in which efficient algorithms need more samples than are information-theoretically necessary.
- [[Statistical query lower bounds]] — the limits of learning by statistical queries, and what gradient methods cannot learn.
- [[Low-degree polynomial method]] — predicting the limits of efficient algorithms by what polynomials of low degree in the data can detect.

## Dynamics and geometry

- [[Stochastic differential equation approximations of SGD]] — continuous-time models of SGD and the conditions under which they are valid.
- [[Optimal transport and Wasserstein gradient flows]] — the geometry in which mean-field training is a gradient flow.
- [[Geometric deep learning]] — symmetry and equivariance as the organizing principle of architectures.
- [[Information geometry]] — the geometry of families of probability distributions, behind natural gradient methods.
- [[Renormalization group and deep learning]] — the analogies between coarse-graining in physics and the layers of a network.
- [[Algebraic geometry of neural networks]] — the set of functions that a network computes as an algebraic variety: its dimension, its singularities and the critical points of the loss on it.
