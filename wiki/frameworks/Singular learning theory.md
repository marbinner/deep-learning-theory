---
type: framework
summary: Bayesian learning theory for models whose parameters are not identifiable, in which a rational learning coefficient at most half the parameter count takes the place of the parameter count.
aliases: [SLT]
home: "[[Frameworks]]"
prerequisites: ["[[Bayesian deep learning]]", "[[Statistical mechanics of learning]]"]
review: draft
---

> [!claim]
> In a model whose parameters are not identifiable, as in a rectified network with a hidden layer, the Bayesian free energy is the loss at the truth times the number of samples plus a rational learning coefficient — at most half the parameter count when the truth is realizable, and fixed by the geometry of the set of parameters that reproduce the truth — times the logarithm of the number of samples, and the average error of the Bayes predictive distribution is that same coefficient divided by the number of samples.

**Singular learning theory** is the Bayesian statistics of models whose parameters are not identifiable. Its object is not a network trained by gradient descent but a posterior over the parameters, and its output is an exact asymptotic formula: a limit as the number of samples grows, not a bound at a finite sample size and not a worst case. What it computes is how fast the evidence of a model accumulates, and how far the prediction of the posterior is from the truth, in a model where several parameter vectors describe the same distribution and the loss is not quadratic near the parameters that describe it best. The answer is a single number attached to the model, the truth and the prior, the [[Learning coefficient (definition)|learning coefficient]], and it is that number and not the parameter count that governs both quantities.

The framework matters for deep learning because its premise holds there. A rectified network with a hidden layer has a degenerate Fisher information matrix at every parameter that is not trivial, and its loss is degenerate at every parameter that reproduces the truth, so the Laplace approximation that underlies the Bayesian information criterion is invalid ([[murfet2023deep]], Section 3; [[watanabe2022recent]], Sections 1 and 3). The framework is where the consequences of that degeneracy are worked out. What it does not do is describe the run that produces a trained network: every statement below is about a posterior given a sample, and the relation between that posterior and stochastic gradient descent is left open by its sources ([[murfet2023deep]], Section 7).

## The idea

### The model is a set, not a point

Classical statistics of a parametric model assumes that the loss has a unique minimum in the parameters and a positive definite curvature there. The set of parameters whose distribution is the true one is then a single point, the loss is quadratic near it, and the number of parameters is the number of directions in which the model can differ from the truth. That is what it means for a model to be regular ([[murfet2023deep]], Section 3).

In a model with a hidden layer none of this holds. Two parameter vectors can give the same distribution — a rectified network can be rescaled so that its weights change and its output does not — so the set of parameters that reproduce the truth is a set of positive dimension and not a point ([[murfet2023deep]], Appendix A.1).

![[Strictly singular model (definition)]]

The consequence is a set of true parameters that is an analytic set with singularities of its own, and a divergence from the truth that vanishes on it and is not quadratic near it ([[watanabe2022recent]], Section 3). The classical expansions of the free energy and of the error come from replacing the integrand by a Gaussian around the minimum of the loss, and a singular model gives no single minimum around which to do it ([[watanabe2022recent]], Section 1).

That the premise holds for a network is a theorem and not an assumption.

![[Rectified neural networks are strictly singular]]

### The coefficient

The way out is algebraic. Hironaka's resolution theorem gives a change of coordinates, from a manifold onto the parameter space, on which the divergence from the truth is a product of powers of the coordinates and the prior times the Jacobian of the change is a positive analytic function times a monomial ([[watanabe2022recent]], Section 3); Murfet et al. cite the theorem only for that existence ([[murfet2023deep]], Section 7). On those coordinates the integral that defines the evidence of the model becomes a finite sum over local coordinates of integrals over $[0,1]^d$ of powers of the coordinates, and the whole of the asymptotics follows from the exponents ([[watanabe2022recent]], Section 4.1).

The exponents are what the theory is about. The **real log canonical threshold**, or learning coefficient, of the triplet of a model, a truth and a prior is minus the largest pole of the zeta function of the triplet, the integral of the divergence raised to a complex power against the prior; and it is also the exponent with which the volume of the parameters whose divergence is below a tolerance grows as the tolerance shrinks ([[watanabe2022recent]], Sections 3 and 4.1). It is a birational invariant: any resolution of the singularities gives the same number, and in a regular model whose prior is positive at the true parameter it is half the parameter count.

![[Learning coefficient (definition)]]

The coefficient is a count of the directions in which the distribution changes, weighted by how fast it changes, and not a count of the parameters. Directions in which the parameters move without changing the distribution are free: they enlarge the volume of near-optimal parameters and lower the exponent, which is half the volume codimension that Murfet et al. work out in their Section 4 ([[murfet2023deep]], Section 4). The framework is the working out of that sentence for the evidence of the model, for the error of its prediction, and for the criteria by which models are compared.

### Three consequences

Each of the three is a separate statement, and the article shows them where they belong. The first is the expansion of the free energy, whose coefficient of the logarithm of the sample size is the learning coefficient and not half the parameter count. The second is the error of the prediction that the posterior makes, which is the same coefficient over the sample size. The third is the ordering of models: in a strictly singular model the coefficient can be far below half the parameter count, so it is possible for a deep network to have a high marginal likelihood, which the source reads as consistent with its empirical success ([[murfet2023deep]], Section 3).

![[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]]

The term that the coefficient replaces is the one the Bayesian information criterion is built on. That criterion approximates the log evidence of a model by the sample loss at the maximum likelihood estimate plus half the parameter count times the logarithm of the sample size, and Watanabe reports that the second term is the coefficient, and that an estimate of it gives a criterion, the singular Bayesian information criterion, that applies to singular models as the classical one applies to regular models ([[watanabe2022recent]], Section 5.2). Watanabe also reports a second criterion, the widely applicable Bayesian information criterion, which is an expectation of the sample loss at an inverse temperature of one over the logarithm of the sample size and which has the same expansion to the order of the logarithm without any knowledge of the coefficient ([[watanabe2022recent]], Section 5.2).

## A worked example

A case in which the coefficient can be computed and compared with the parameter count, and which is small enough to follow, is reduced rank regression, and Murfet et al. compute it in their appendix ([[murfet2023deep]], Appendix A.2).

> [!notation]
> - $r$ — the inner dimension of the factorization, which is also the dimension of the label.
> - $A$ — the first factor of the model, a matrix in $\mathbb{R}^{d \times r}$.
> - $C$ — the second factor, a square matrix in $\mathbb{R}^{r \times r}$.
> - $A^\star$, $C^\star$ — the factors of the truth, which the model reproduces at these values.
> - $V(\varepsilon)$ — the volume of the parameters within a tolerance of the divergence at the truth.
> - $\varepsilon$ — the tolerance on the divergence from the truth.
> - $u$ — the perturbation of the first factor.
> - $v$ — the perturbation of the second factor.

The model assigns to the label $y \in \mathbb{R}^r$ of an input $x \in \mathbb{R}^d$ a normal density centred at $C A x$, with $A \in \mathbb{R}^{d \times r}$ and $C \in \mathbb{R}^{r \times r}$, so that the parameter is the pair of matrices and its dimension is $p = dr + r^2$. The truth is the same model at a pair $A^\star, C^\star$, and the divergence from it is the squared distance between the two products,

$$D(A, C) = \lVert C A - C^\star A^\star \rVert^2 ,$$

up to a positive factor that the source shows is smooth and bounded near the truth.

The set of true parameters is the set of pairs at which the product is $C^\star A^\star$. Since $C$ is square and invertible on that set, the set is the graph of $A = C^{-1} C^\star A^\star$ over the invertible matrices $C$, so it is a smooth manifold of dimension $r^2$ and not a point, and the number of parameters is not the number of directions in which the distribution changes. What the source does is exhibit coordinates in which the divergence is a positive function times the squared norm of the part of the parameter that moves it: with $A$ perturbed by $u$ and $C$ by $v$, the product changes by $(C^\star + v)u$, so the divergence is $\lvert (C^\star + v) u \rvert^2$, which is quadratic in the $dr$ entries of $u$ with a coefficient bounded away from zero. The volume of the parameters within a tolerance of the truth is therefore proportional to the tolerance raised to $dr/2$ — the model is minimally singular in the source's sense, and in that case the coefficient is half the number of directions in which the divergence changes ([[murfet2023deep]], Section 4) — and the coefficient is

$$\Lambda = \frac{dr}{2} , \qquad \text{while} \qquad \frac{p}{2} = \frac{dr + r^2}{2} .$$

With $d = r = 3$ the model has $18$ parameters and half of them is $9$, whereas the coefficient is $9/2$ ([[murfet2023deep]], Appendix A.2). The gap is $r^2/2$, the contribution of the $r^2$ directions along the set of true parameters, in which the parameters move and the distribution does not.

Two things in the example are worth reading closely. The first is that the coefficient is a half-integer here and not an integer, which is what a count of directions cannot be: $2\Lambda$ is the number of directions in which the distribution changes, and it need not be even. The second is that the answer did not need the loss to be a function of the parameters in any particular form; it needed the zero set of the divergence to be resolved, which in this example was possible by hand because the zero set is smooth. For a network the zero set is not smooth, and that is where the difficulty of the framework lies: Murfet et al. say that no theoretical coefficient and no estimation procedure are known for modern networks ([[murfet2023deep]], Section 7). They write the two factors as `A` and `B`; the second is written $C$ here because $B$ is the batch size in this wiki's notation.

## What it has explained

### Why the evidence of a network can be large

A model with $p$ parameters has an evidence that the classical criterion charges $p/2$ times the logarithm of the sample size for. For a network of a million weights that charge is enormous, and Murfet et al. say that one should almost never adopt a network according to that criterion, whereas it is possible for a network to have a high marginal likelihood, which they read as consistent with its empirical success ([[murfet2023deep]], Section 3). The framework gives the charge as the coefficient, which is at most half the parameter count in a strictly singular model whose truth is realizable and which can be far below it ([[watanabe2022recent]], Section 3; [[murfet2023deep]], Section 3). Murfet et al. report estimates for two-layer rectified networks that are more than an order of magnitude below what a model with the same number of effective directions would give ([[murfet2023deep]], Section 6), which is a measurement in small networks and not a computation for a large one.

### Why the predictive distribution beats a point estimate

In a regular model the Bayes predictive distribution, the maximum a posteriori estimate and the maximum likelihood estimate have the same leading error. In a singular model they do not: the first has the coefficient over the sample size and the other two have a constant of the same order which the source says is generally larger ([[murfet2023deep]], Section 5). The source measures this: it reports that approximating the posterior in the last layers alone improves the generalization error of a small network over its maximum a posteriori estimate, and that a Laplace approximation of the same layers does worse still ([[murfet2023deep]], Section 5).

![[The average generalization error of the Bayes predictive distribution is the learning coefficient over the sample size]]

### Why the curvature of a minimum is the wrong measure

The coefficient is invariant under a smooth invertible change of the parameters that leaves the loss unchanged, so the rescaling symmetry of a rectified network does not change it, while a measure built on the eigenvalues of the Hessian changes under exactly that rescaling ([[The local learning coefficient is invariant under a local change of parameters]]; [[murfet2023deep]], Section 4). The framework therefore explains why sharpness and the spectrum of the Hessian are not the right measures of the complexity of a minimum: they count directions without regard to whether the distribution changes along them, and in a singular model many directions do not ([[murfet2023deep]], Section 4). The local version of the coefficient, which takes one minimum rather than the whole model, is the [[Local learning coefficient]]; it is the form in which the framework has been applied to trained networks.

### Why a simpler truth gives a more singular model

The coefficient depends on the truth and not only on the model: two truths learned by the same model class have different coefficients, whereas in a regular model the coefficient is half the parameter count whatever the truth is. Murfet et al. state the expectation, from the theory of resolution, that a truth which is simpler relative to the model leaves a more degenerate set of true parameters and so a smaller coefficient, and it reports estimates for a family of two-layer networks whose coefficient rises as the truth becomes more complicated ([[murfet2023deep]], Section 6). The estimates are in that paper's Table 2, and they are the framework's own check of the direction of the effect in small networks.

## Where it stops working

- **It is a theory of the posterior, and training is not the posterior.** Every statement above is about a distribution over the parameters given a sample. Whether stochastic gradient descent samples from it, or approaches the predictor that the framework analyses, is stated as an open problem by the source and not answered by any result on this page ([[murfet2023deep]], Section 7).
- **The predictive distribution is intractable, and its approximations are not covered.** The coefficient over the sample size is a statement about the exact Bayes predictive distribution, and the source says that a serious theory is needed before the same relation can be claimed for a variational or Laplace approximation of it, because the free energy and the error of an approximate predictor may have different coefficients ([[murfet2023deep]], Section 5). The source reports a case of a one-hidden-layer network in which the two coefficients differ, and says that a theory of approximate posteriors will need to establish which coefficient they have.
- **The coefficient is known in closed form for few models.** Resolution of singularities is constructive, but the blow-ups are not feasible in high dimension: Murfet et al. report that theoretical coefficients have been catalogued for small networks and that none are known for a modern network ([[murfet2023deep]], Section 7), and the review lists the classes of model whose coefficients have been found by developing a resolution for them ([[watanabe2022recent]], Section 3). What is left for a trained network is estimation, which measures the coefficient of a particular model, truth and prior rather than deriving it, and which is what the [[Local learning coefficient estimator (definition)|local learning coefficient estimator]] does.
- **The truth is assumed to be realizable, and Murfet et al. say that real-world distributions are not.** Every statement above assumes that some parameter reproduces the true distribution. Watanabe says that the case in which the truth is neither realizable nor regular has a different free energy, and Murfet et al. list unrealizable truths as an open direction, connected to the power laws of the loss in language models ([[watanabe2022recent]], Section 4.2; [[murfet2023deep]], Section 7).
- **Analyticity is assumed and fails for a rectified network.** The resolution theorem applies to an analytic divergence, and the divergence of a rectified network from a realizable truth is in general only twice differentiable, which the source shows with a minimal example ([[murfet2023deep]], Appendix A.1, Example 4). It reports that the theory is used for such networks anyway, and that the estimates for a rectified network agree with those for a smooth activation that approaches it ([[murfet2023deep]], Section 6).
- **The coefficient is a property of the prior as well as of the model and the truth.** In a singular model it depends on the triplet, whereas in a regular model it depends only on the model and the prior ([[murfet2023deep]], Section 6). The review gives the prior's effect as two properties: if some true parameter has a vanishing Hessian of the loss and the prior is positive there, the coefficient is strictly below half the parameter count, whereas the Jeffreys prior, which vanishes at the singularities, gives at least half of it ([[watanabe2022recent]], Section 3).
- **Nothing here bounds a finite-sample error.** The formulas are limits in the sample size, with a random term of order one that the coefficient does not describe, and they say nothing about the error of a network trained on a particular sample ([[watanabe2022recent]], Section 5.2).
