---
type: concept
summary: "The number of gradient evaluations that any first-order method needs to find an approximately stationary point."
home: "[[Optimization]]"
prerequisites: ["[[Critical point]]", "[[Epsilon-stationary point]]", "[[Lipschitz gradient of the training objective]]", "[[Convergence of SGD on nonconvex objectives]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> On a smooth nonconvex objective with bounded initial suboptimality, reaching a point whose gradient norm is at most $\varepsilon$ needs at least polynomially many oracle queries in $1/\varepsilon$: $\varepsilon^{-2}$ for algorithms with all derivatives even at first order, $\varepsilon^{-8/5}$ for deterministic first-order methods with higher-order smoothness, and $\varepsilon^{-4}$ for randomized stochastic first-order methods with bounded-variance gradient noise.

**Lower bounds for nonconvex optimization** are worst-case guarantees on the number of oracle queries that an algorithm needs to find a point with small gradient norm on a smooth objective that need not be convex. They answer the converse of the convergence guarantees on [[Convergence of SGD on nonconvex objectives]]: instead of asking how many steps a particular method takes, they ask how few queries any method in a class can get away with on the hardest smooth function. The main results are the all-derivative bounds of [[carmon2020lower]], the deterministic first-order bounds of [[carmon2021lower]], and the randomized stochastic bounds of [[arjevani2023lower]]. All three hold for general smooth functions rather than for a particular network, data distribution or target, and all three measure the gradient norm rather than the distance to a minimizer or the loss value.

## Intuition

A nonconvex smooth objective may have many local minima, saddles and other critical points, so asking for a global minimizer in the worst case is too much. The standard relaxation is to ask for an [[Epsilon-stationary point|approximately stationary point]], one whose gradient norm is small. A small gradient is a necessary condition for being near a local minimum, but it is not sufficient to identify one: a saddle or a shallow maximum also has zero gradient. The lower bounds on this page show that even this weaker goal has a real worst-case cost.

The difficulty is informational rather than local. The lower-bound constructions build a smooth function whose derivatives are revealed one coordinate at a time, so that a first-order method sees a zero partial derivative in a coordinate until it has explored the earlier coordinates. This is the zero-chain mechanism used in [[carmon2021lower]] and [[carmon2020lower]]: the hard function is assembled from a chain of coordinates, and a zero-respecting algorithm can enlarge the support of its queries by at most one coordinate per step. An orthogonal rotation then hides the chain from an arbitrary deterministic algorithm, and a distribution over such rotations extends the argument to randomized algorithms. The construction must live in a dimension that grows with $1/\varepsilon$ and with the number of queries, because there are algorithms whose cost trades dimension for a better dependence on $1/\varepsilon$ ([[carmon2020lower]], Section 1.2).

The resulting exponents separate several oracle models. When an algorithm may query every derivative of the objective, the cost at smoothness order $r$ is $\varepsilon^{-(r+1)/r}$, which is $\varepsilon^{-2}$ at $r=1$ and approaches $\varepsilon^{-1}$ as $r$ grows, matching the rates of gradient descent, cubic-regularized Newton's method and higher-order regularization. Restricting to deterministic methods that see only values and gradients makes the problem strictly harder when the objective is very smooth: even with Lipschitz derivatives of every order, the cost cannot fall below order $\varepsilon^{-8/5}$, and with only a Lipschitz Hessian the sharper lower bound is order $\varepsilon^{-12/7}$. If the gradient is estimated by a randomized bounded-variance oracle, the worst-case cost rises to order $\varepsilon^{-4}$; adding mean-squared smoothness of the stochastic gradient brings the leading dependence down to order $\varepsilon^{-3}$.

## The smallest model that shows it

There is no fixed-dimensional hard instance behind these bounds. The sources explain that a lower bound for the dimension-independent complexity of finding stationary points must use instances whose dimension grows with $1/\varepsilon$, because there are algorithms that trade dimension for a better dependence on $1/\varepsilon$ ([[carmon2020lower]], Section 1.2). Their hard constructions therefore live in a dimension that diverges as the target accuracy shrinks ([[carmon2020lower]], Section 1.2; [[carmon2021lower]], Theorem 2).

The smallest mechanism that shows the difficulty is the zero-chain structure in proofs of [[carmon2021lower]]. A first-order query at a point returns the values and gradients at that point, and the constructed objective is arranged so that a coordinate's partial derivative is zero until an earlier coordinate in the chain has been made nonzero. Initially the algorithm sees only the first coordinate; after it moves far enough in that coordinate, the second becomes visible, and similarly onward. Until the chain has advanced through many coordinates, the gradient at every query point stays larger than $\varepsilon$. Since an arbitrary deterministic algorithm need not respect the coordinate order, the construction is rotated by an orthogonal matrix; an algorithm's first queries reveal the orientation only one coordinate at a time, which is enough to preserve the chain argument. Extending this rotated first-order construction to randomized first-order algorithms is left open in [[carmon2021lower]], Section 6.2; the distribution over randomly rotated functions that defeats every randomized algorithm belongs to the all-derivative construction of [[carmon2020lower]], Section 5.

The hard function is smooth and bounded below, and its objective value decreases by only a bounded amount per revealed coordinate; the initial suboptimality bound and the smoothness constants set the scale of the lower bound. The argument does not show that a particular objective seen in practice is hard, nor that the hard function is a neural-network loss with a given architecture, data distribution or target.

## Formal statement

The quantity being bounded is the cost of reaching a point of small gradient:

![[Epsilon-stationary point]]

The lower bounds count accesses to the objective or its stochastic gradient oracle:

![[Oracle query complexity]]

### All derivatives

The first family of results allows an algorithm to query the value and every derivative of the objective at a point, including derivatives of order higher than the first:

![[All-derivative algorithms need at least epsilon to the minus r plus one over r queries]]

For $r=1$, the lower bound is order $\Delta U \varepsilon^{-2}$ and matches gradient descent on a smooth function with bounded initial suboptimality. For $r=2$, it is order $\varepsilon^{-3/2}$ and is matched by cubic-regularized Newton's method; for general $r$ the exponent $(r+1)/r$ approaches one, and the source states the matching upper bound by $r$-th order regularization methods ([[carmon2020lower]], Section 1.3). The theorem applies to randomized algorithms with an all-derivative oracle and is tight to within constants in the $r$-th order smooth class.

### Deterministic first-order methods

Restricting the algorithm to values and gradients changes the answer when the objective is smoother than Lipschitz gradient:

![[Deterministic first-order methods need at least epsilon to the minus twelve sevenths queries with a Lipschitz Hessian]]

![[Deterministic first-order methods need at least epsilon to the minus eight fifths queries with higher-order smoothness]]

Both statements require a deterministic first-order algorithm, a smooth objective with bounded initial suboptimality and a small target accuracy relative to the smoothness constants. The second says that even an objective with Lipschitz derivatives of all orders cannot push a deterministic first-order method below the exponent $8/5$; the first sharpens the exponent to $12/7$ when only the first two derivatives are Lipschitz. The source states these bounds for zero-respecting algorithms and then transfers them to all deterministic first-order algorithms, and explicitly does not extend them to randomized first-order methods ([[carmon2021lower]], Section 6.2).

### Randomized stochastic first-order methods

When only unbiased gradient estimates with bounded variance are available, the lower bound is larger than in the deterministic first-order setting:

![[Randomized stochastic first-order methods need at least epsilon to the minus four queries under bounded variance]]

Adding a mean-squared smoothness property to the stochastic gradient produces a faster rate in the accuracy, with two terms:

![[Randomized stochastic first-order methods need at least epsilon to the minus three queries under mean-squared smoothness]]

The two stochastic results hold for every number of simultaneous batch queries per round and for all randomized algorithms following the stochastic first-order protocol. The source proves the first for bounded-variance oracles, which include the usual minibatch gradient oracle of stochastic gradient descent, and the second for oracles whose gradient estimates satisfy mean-squared smoothness, which include the variance-reduction setting. The source's lower bounds are distributional: a single distribution over hard functions and oracle responses defeats every randomized algorithm with high probability, which implies the minimax lower bound.

## Evidence and limits

All five statements are proved theorems, not empirical findings or conjectures. The all-derivative theorem is proved by a zero-chain construction followed by a probabilistic orthogonal rotation argument ([[carmon2020lower]], Section 5). The deterministic first-order bounds use a first-order zero-chain with higher-order smoothness and an orthogonal-invariance reduction from zero-respecting to general deterministic algorithms ([[carmon2021lower]], Section 5). The stochastic bounds lift a zero-respecting construction to a distribution over hard functions and oracle responses that defeats every randomized algorithm, and extend it to simultaneous batch queries and a mean-squared smoothness constraint ([[arjevani2023lower]], Sections 3 to 4 and Appendix B).

The oracle setting leaves data, target, architecture and initialization unrestricted and absent: these are statements about all smooth functions on $\mathbb{R}^d$ of any sufficiently high dimension, not about training a particular network on a particular sample. They therefore name no model system or architecture and do not establish that the lower bound is attained by a neural network objective. They also say nothing about which critical point a method reaches, whether it is a local minimum, or what loss it obtains; the quantity bounded is the number of oracle queries needed to make the gradient norm small.

Several questions remain open in the sources. For deterministic first-order methods with higher-order smoothness, the lower bounds leave a gap of order $\varepsilon^{-1/28}\log(1/\varepsilon)$ at second order and $\varepsilon^{-1/15}\log(1/\varepsilon)$ at order at least three to the best known upper bounds, and the source leaves the randomized first-order question open ([[carmon2021lower]], Sections 5 and 6.2). For the stochastic mean-squared smooth setting, the source leaves open whether the $\varepsilon^{-3}$ rate is achievable with a single query, and whether the lower bounds extend to almost-surely bounded noise or almost-surely smooth stochastic gradients ([[arjevani2023lower]], Section 6). The all-derivative lower bound is stated for a dimension that grows polynomially with the accuracy and the number of queries, so it is not a lower bound for a fixed low-dimensional problem.

## Relation to other ideas

The bounds are the complementary side of the upper bounds on [[Convergence of SGD on nonconvex objectives]]. Under an unbiased gradient with bounded variance, stochastic gradient descent reaches a point of expected gradient norm at most $\varepsilon$ in $O(\Delta U \varepsilon^{-2} + \Delta U \nu^2 \varepsilon^{-4})$ oracle queries on a smooth nonconvex objective, and the bounded-variance lower bound above is of order $\Delta U \nu^2 \varepsilon^{-4}$ in the small-accuracy regime; thus the two match up to constants in that regime. In the noiseless limit, the all-derivative bound at $r=1$ matches the $O(\Delta U \varepsilon^{-2})$ bound of [[Gradient descent (definition)|gradient descent]].

The mean-squared smoothness condition in the stochastic lower bound is the same regularity condition used to analyse methods with variance reduction, the theory of which is surveyed on [[Variance reduction in deep learning]]. The separation between the exponents $4$ and $3$ says that a bounded-variance oracle with no relation between the noise at nearby points forces the slower rate, while mean-squared smoothness is enough to allow the faster one, at least when multiple simultaneous queries are available. The deterministic first-order bounds also show that adding smoothness of higher derivatives helps first-order methods only up to a limit, in contrast with methods that are allowed to query those derivatives directly; the contrast with convex objectives is recorded in [[carmon2021lower]], where accelerated first-order methods reach a stationary point at the much smaller order $\varepsilon^{-1}$ up to a logarithm. These lower bounds apply to all methods in their stated oracle classes and therefore also frame the convergence guarantees of particular optimizers on [[Convergence of adaptive methods]] and of stochastic methods on [[Stochastic gradient descent (definition)|stochastic gradient descent]].
