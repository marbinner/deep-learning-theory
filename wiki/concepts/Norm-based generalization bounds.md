---
type: concept
summary: Bounds on the generalization error of a network that scale with norms of its weights and its margin rather than with the number of its parameters.
home: "[[Generalization]]"
prerequisites: ["[[Rademacher complexity]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A network's capacity can be bounded by norms of its weights and the size of its margin rather than by its parameter count, and for some network classes the dependence on the norm is tight, but on the trained convolutional networks that [[jiang2020fantastic]] measured, the spectral bound correlated negatively with the generalization gap.

A **norm-based generalization bound** controls the difference between the test and training error of a network by the size of its weights and the confidence of its predictions, and not by the number of its parameters. The idea comes from linear classifiers: [[neyshabur2015norm]] recalls that the capacity of $\ell_{2}$-regularized linear predictors is bounded in terms of the norm alone, when the norm of the data is also bounded, even in infinite dimension (its Section 1). For a network the norm of the whole weight vector is replaced by a product of the norms of the layers, as [[neyshabur2015norm]] does for the group norm and as [[neyshabur2018pacbayes]] does for the spectral norms, and the margin enters as the gap between the score of the correct class and the largest other score. Such bounds matter because a network that fits its training set can have more parameters than training examples ([[neyshabur2018pacbayes]]): as [[bartlett2017spectrally]] put it, an analysis based solely on the number of possible labellings on a finite training set is doomed: if the function class can fit all possible labels, then this analysis can not distinguish it from the collection of all possible functions.

## Intuition

A hypothesis class that can fit every labelling of a sample has no capacity control at all: with hard-threshold activations, the classical VC dimension of a network is, up to logarithmic factors, equal to the number of its edges ([[neyshabur2015norm]]), and [[bartlett2017spectrally]] observe that a bound based on it cannot distinguish a network that fits all labels from the collection of all functions. Norm-based bounds take a different route. They restrict the class to the functions that some weight setting of bounded norm can compute, and they measure the capacity of that class on the sample through its [[Rademacher complexity]]. The group-norm bound below has no dependence on the width when $q \le p^\star$, as [[neyshabur2015norm]] shows, and in that case the source states the bound for an infinite-width layered network.

Three norms recur. The **group norm** takes an $\ell_p$ norm over the incoming weights of each unit and then an $\ell_q$ norm over the units, or aggregates the layers by multiplication; bounding the $\ell_p$ norm of each unit's incoming weights separately is the [[Max-norm constraint]]; the **path norm** sums over the paths from the inputs to the output the product of the absolute values of the weights along the path; the **spectral norm** of a layer is its largest singular value, and, as [[arora2018stronger]] notes for a ReLU network whose nonlinearities are $1$-Lipschitz, the product of the spectral norms of the layers is an upper bound on the Lipschitz constant of the network. A ReLU network is homogeneous: scaling the incoming weights of a unit by a constant and the outgoing weights by its inverse leaves the computed function unchanged, as [[neyshabur2015norm]] uses. The norms therefore measure a representation of the function and not the function alone, and the bounds are stated for the smallest norm over the representations.

## The smallest model that shows it

Take a linear predictor, which is the induction base of the group-norm bound below: a network of depth $L = 1$. Take $p = 2$ and $q = 2$. The layer-wise group norm is then the Euclidean norm $\Gamma$ of the weight vector, and the bound reads

$$\operatorname{Rad}_n \le \Gamma\,\mathcal{R}^{\mathrm{linear}},$$

where $\mathcal{R}^{\mathrm{linear}}$ is the Rademacher complexity of the linear predictors of unit Euclidean norm on the same sample. The explicit form of the bound that [[neyshabur2015norm]] proves for $1 \le p \le 2$ (Lemma 15) gives

$$\mathcal{R}^{\mathrm{linear}} \le \sqrt{\frac{\min\{p^\star, 4\log(2d)\}\max_i \lVert x_i \rVert_{p^\star}^2}{n}},$$

where $p^\star$ is the conjugate exponent $1/p^\star + 1/p = 1$. At $p = 2$ the conjugate exponent is $p^\star = 2$, so the minimum is $2$ unless $4\log(2d)$ is smaller, and the norm $\lVert x_i \rVert_{p^\star}$ in the display is the Euclidean norm $\lVert x_i \rVert_2$; the class of linear predictors whose weight vector has norm at most $\Gamma$ then has Rademacher complexity at most $\Gamma\sqrt{\min\{p^\star,4\log(2d)\}\max_i \lVert x_i \rVert_2^2/n}$, and the input dimension enters through that second branch. The network bounds below replace the norm of the weight vector by a product of the norms of the layers.

## Formal statement

The first bound is for the class of ReLU networks on a layered graph whose layer-wise group norm is bounded. It controls the [[Rademacher complexity (definition)]] of the class and makes the dependence on the width and the depth explicit.

![[A group-norm bound controls the Rademacher complexity of a ReLU network class]]

The group norm aggregates the layers by multiplication. A second norm, the path norm, sums over the paths through the network, and its bound does not depend on the width at all, which lets it hold on any directed acyclic graph and not only on a layered one.

![[A path-norm bound controls the Rademacher complexity of a network on any graph]]

The third bound is for the classification error itself rather than for the Rademacher complexity of a class. It is stated through the margin, and its leading term is the product of the spectral norms of the layers divided by the margin.

![[A spectral-norm bound controls the margin error of a network]]

A PAC-Bayes argument reaches a bound with the same product of spectral norms, whose second term is the Frobenius norms of the layers over their spectral norms. The two bounds are not directly comparable: [[neyshabur2018pacbayes]] says its bound and the $(2,1)$-norm bound of [[bartlett2017spectrally]] each dominate in a different regime, roughly depending on the sparsity of the weights, and says the $(2,1)$-norm bound is strictly better than its Frobenius-norm bound, while [[bartlett2017spectrally]] say that bound never improves on their Theorem 1.1 and can be derived from it.

![[A PAC-Bayes bound scales with the product of spectral norms over the margin]]

## Evidence and limits

The lower bound is evidence that the product of the spectral norms is the dependence the bound should have: for ReLU networks whose non-output dimensions are at least two, the Rademacher complexity of the class with spectral norms bounded by a radius is at least a constant times the norm of the data matrix times that radius.

![[A Rademacher lower bound for ReLU networks scales with the product of spectral norms]]

The group-norm bound carries a factor that grows with the width unless $1/p + 1/q \ge 1$, and the same paper shows that this width dependence is unavoidable when $1/p + 1/q < 1$, for depth at least 3, by shattering $2^d$ points with a network whose group norm shrinks as the width grows (Theorem 3 of [[neyshabur2015norm]]). The same paper shows that controlling the overall group norm rather than the layer-wise one forces a sample complexity that grows exponentially with the depth, and that the depth enters the bounds exponentially even when the layer-wise norm is bounded (Section 6 of [[neyshabur2015norm]]). The path-norm bound of Corollary 7 carries a factor $4^{d-1}$ that grows with the depth even when $1/p + 1/q \ge 1$ and the width drops out (Section 6 of [[neyshabur2015norm]]).

[[jiang2020fantastic]] measures the spectral bound on trained convolutional networks and compares it with their generalization gap over a grid of hyperparameters.

![[The spectral bound is negatively correlated with the generalization gap across hyperparameters]]

The measurement is over one family of convolutional networks on two image datasets. It is a correlation over those networks, not a theorem that the spectral bound is loose in general: the paper says that a correlation does not establish a causal relationship between a complexity measure and the generalization error (its Section 2.2).

## Relation to other ideas

Norm-based bounds are one branch of [[Uniform convergence]]: they bound the capacity of a function class and then apply a [[Rademacher complexity]] argument. [[Margin theory]] supplies the other ingredient of the spectral bounds, which are stated at a margin, and [[bartlett2017spectrally]] observe that the weight matrices continue to grow during training while the margin distributions converge. The [[Generalization puzzle]] is the question they address: [[neyshabur2018pacbayes]] says a bound that depends on the norms of the layers and not on the number of parameters can explain the good generalization of over-parametrized networks.

The bounds are related to [[Compression bounds]]: the compression framework of [[arora2018stronger]] recovers the PAC-Bayes bound of [[neyshabur2018pacbayes]] with an elementary proof (Theorem 2.2), by compressing each layer to a matrix of rank at most its stable rank divided by $\delta^2$. The bounds are about classes of networks, not about the output of a training algorithm; the empirical study above finds that the spectral bound moves in the opposite direction to the generalization gap across the hyperparameters it varies. [[bartlett2017spectrally]] say that what is missing is an analysis showing that stochastic gradient descent returns large-margin predictors.
