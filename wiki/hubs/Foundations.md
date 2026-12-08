---
type: hub
summary: The mathematics and basic machine learning that the rest of the wiki assumes, stated in the notation used here.
symbol: '\mathbb{R}^d'
lists: foundation
---

Foundation pages are short and self-contained. They exist so that articles can link to a definition instead of repeating it, and so that the whole wiki uses one [[Notation|notation]]. They are not a substitute for a textbook.

## The learning setup

- [[Supervised learning setup]] — data, hypothesis, loss, and population and empirical risk.
- [[Bias-variance decomposition]] — test error split into approximation error and sensitivity to the training sample.
- [[Gradient descent]] — the basic iteration, its stability threshold and its convergence on smooth objectives.
- [[Stochastic gradient descent]] — gradient descent with gradients estimated on minibatches.
- [[Backpropagation]] — computing the gradient of a composition by the chain rule in reverse.
- [[Convex optimization basics]] — smoothness, strong convexity and the convergence rates they give.
- [[Activation functions]] — the common non-linearities and the properties theory relies on, such as homogeneity and smoothness.
- [[Homogeneous networks]] — networks whose output scales as a power of the weights, as with ReLU units and no biases.

## Linear algebra and probability

- [[Singular value decomposition]] — the factorization behind low-rank structure, pseudoinverses and principal components.
- [[Pseudoinverse and least squares]] — the minimum-norm solution of a linear system.
- [[Concentration inequalities]] — how sums of independent variables concentrate around their mean.
- [[High-dimensional geometry]] — volumes, near-orthogonality and other ways in which high dimension defies intuition.
- [[Gaussian processes]] — distributions over functions defined by a kernel.
- [[Reproducing kernel Hilbert spaces]] — the function spaces in which kernel methods live.
- [[Marchenko-Pastur law]] — the limiting spectrum of the sample covariance of pure noise.
- [[Hermite polynomials]] — the orthogonal basis for functions of Gaussian inputs, used to decompose activations and targets.

## Tools from other fields

- [[VC dimension]] — the largest number of points a class can label in every possible way.
- [[Stochastic calculus basics]] — Brownian motion, Ito's formula and the Fokker-Planck equation.
- [[Statistical mechanics basics]] — partition functions, free energy, order parameters, and quenched and annealed averages.
- [[Information theory basics]] — entropy, mutual information and Kullback-Leibler divergence.
