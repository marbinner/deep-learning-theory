---
type: hub
aliases: [Foundations of deep learning theory]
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
- [[PAC learning]] — learning a class to a given accuracy with a given confidence from a number of samples that the class determines.
- [[Minimax lower bounds]] — the error that no estimator can beat over a class of problems, and the reductions to testing that prove it.
- [[Surrogate losses]] — convex losses that stand in for the classification error, and when minimizing the one minimizes the other.
- [[Smoothness classes]] — the classes of Hölder, Sobolev and Besov, the targets for which rates of approximation and estimation are stated.
- [[Variational inference]] — approximating a posterior by the best member of a tractable family, and the evidence lower bound that training maximizes.
- [[Maximum likelihood estimation]] — fitting a model by the probability it gives the data: consistency, asymptotic normality, and what the estimate converges to when the model is misspecified.
- [[Cross-validation and model selection]] — estimating the test error from held-out data and choosing among models by it.
- [[Markov decision processes]] — states, actions, rewards and the Bellman equations: the setting of reinforcement learning.
- [[Multi-armed bandits]] — the simplest problem of exploring against exploiting, with its regret bounds.

## Linear algebra and probability

- [[Singular value decomposition]] — the factorization behind low-rank structure, pseudoinverses and principal components.
- [[Pseudoinverse and least squares]] — the minimum-norm solution of a linear system.
- [[Concentration inequalities]] — how sums of independent variables concentrate around their mean.
- [[High-dimensional geometry]] — volumes, near-orthogonality and other ways in which high dimension defies intuition.
- [[Gaussian processes]] — distributions over functions defined by a kernel.
- [[Reproducing kernel Hilbert spaces]] — the function spaces in which kernel methods live.
- [[Marchenko-Pastur law]] — the limiting spectrum of the sample covariance of pure noise.
- [[Hermite polynomials]] — the orthogonal basis for functions of Gaussian inputs, used to decompose activations and targets.
- [[Bayesian inference]] — prior, likelihood, posterior and the predictive distribution.
- [[Matrix perturbation theory]] — how the eigenvalues and eigenvectors of a matrix move when the matrix is perturbed.
- [[Divergences between distributions]] — total variation, Kullback-Leibler, Wasserstein and others: what each measures and the inequalities between them.
- [[Compressed sensing]] — recovering a sparse vector from few linear measurements: the conditions on the measurements and the algorithms.
- [[Stochastic approximation]] — iterations driven by noisy estimates, the conditions on their step sizes and the differential equation that they follow.
- [[Principal component analysis]] — the directions of largest variance of data, and how well a sample recovers them.
- [[Exponential families]] — distributions with finitely many sufficient statistics, the setting of generalized linear models and of the softmax output.
- [[Hidden Markov models]] — sequences emitted by a Markov chain that is not observed, and how the hidden state is inferred.
- [[Markov chain Monte Carlo]] — sampling from a distribution by running a Markov chain whose stationary distribution it is, and how long the chain has to run.

## Tools from other fields

- [[VC dimension]] — the largest number of points a class can label in every possible way.
- [[Stochastic calculus basics]] — Brownian motion, Ito's formula and the Fokker-Planck equation.
- [[Statistical mechanics basics]] — partition functions, free energy, order parameters, and quenched and annealed averages.
- [[Information theory basics]] — entropy, mutual information and Kullback-Leibler divergence.
- [[Langevin dynamics]] — gradient descent with Gaussian noise, which samples from a Gibbs distribution.
- [[Gradient flow]] — the continuous-time limit of gradient descent with a small learning rate.
- [[Covering numbers and metric entropy]] — the size of a function class at a given scale, which controls uniform convergence.
- [[Fourier analysis of Boolean functions]] — expanding a function on the hypercube in parities, the language of hardness results for parity-like targets.
- [[Circuit complexity]] — the size and depth of Boolean circuits that compute a function, and the classes that bound what a transformer computes.
- [[Dynamical systems basics]] — fixed points, stability and attractors of an iterated map or a flow.
- [[Group representation theory]] — how a symmetry group acts linearly on a vector space and how the action decomposes into irreducible parts, the language of equivariant layers.
- [[Formal languages and automata]] — the Chomsky hierarchy and the machines that recognize each of its levels, the yardstick for what sequence models compute.
- [[Communication complexity]] — how many bits two parties must exchange to compute a function of their inputs, a source of lower bounds for attention.
- [[Kolmogorov complexity]] — the length of the shortest program that prints an object, and the universal prior built on it.
- [[Kac-Rice formula]] — counting the critical points of a random function by an integral, the tool behind the complexity of spin-glass landscapes.
- [[Structural causal models]] — variables generated as functions of their causes and of noise, and what interventions and counterfactuals mean in such a model.
- [[Spectral graph theory]] — the eigenvalues and eigenvectors of the Laplacian of a graph and what they say about its connectivity: the background of the analyses of graph neural networks.
