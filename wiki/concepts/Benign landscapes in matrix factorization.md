---
type: concept
summary: "Matrix factorization problems whose objective is non-convex in the factors yet has no spurious local minimum, and the conditions under which that is proved."
home: "[[Optimization]]"
prerequisites: ["[[Matrix factorization]]", "[[Spurious local minimum]]"]
frameworks: []
models: ["[[Matrix factorization]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Fitting a matrix through a product of factors is a non-convex problem, but for matrix sensing under a restricted isometry property, for matrix completion with random observations, an incoherent target and a penalty on the factor, and for deep linear networks under a full-rank condition on the training data, every local minimum of the objective is a global minimum; for some matrix completion instances with a deterministic observation pattern it is not, and the objective has exponentially many spurious local minima.

A **benign landscape** is a non-convex objective all of whose local minima are global. The matrix factorization model of [[Matrix factorization]] is a small setting in which the question can be asked of a parameterization rather than of a convex loss: the unknown matrix is written as a product of factors, $Z = U U^\top$, and the fit is done on the factor $U$, so the objective is a quartic polynomial in the entries of $U$ even when the loss in $Z$ is a squared error. A local search that stops at a local minimum of such an objective would be trapped if some local minimum were above the global one, and the results on this page say that under conditions on how the matrix is measured, it is not. The conditions are of two kinds: enough linear measurements, spread out over the matrix, or enough entries observed at random together with a target that is not aligned with the coordinate axes. The page states the theorems for each, the constructed instances in which the property fails, and the case of a deep linear network.

The question is about the objective and not about an algorithm. A theorem that every local minimum is global does not say that gradient descent reaches one; it says that the landscape is not the obstruction. What an algorithm does also depends on the saddle points it has to leave and on the initialization, and those are separate questions.

## Intuition

The map $U \mapsto U U^\top$ is many-to-one. A factor $U$ and the factor $U Q$, for any orthogonal $Q$, give the same matrix, so a continuum of factors has the same loss. The objective is therefore not convex in $U$ even when it is convex in $Z$, and a point can be a local minimum in the factor space without the matrix it produces being the best fit.

> [!notation]
> - $Q$ — an orthogonal matrix of size $r \times r$, the number of columns of the factor.

The proofs rule that out in the same way. At a local minimum the gradient vanishes, and the second-order condition says that the Hessian is positive semidefinite. The first condition ties the residual $Z^\star - U U^\top$ to the subspace spanned by the columns of the factor in matrix sensing, and to the observed entries in matrix completion, and the second says that the loss cannot be lowered by moving the factor in any direction. When the measurements are spread out enough, the two conditions cannot both hold unless the residual vanishes ([[bhojanapalli2016global]], Section 4; [[ge2016matrix]], Section 5).

- **Matrix sensing.** The measurements are inner products with matrices, and the condition is that they preserve the norm of every low-rank matrix up to a constant: the restricted isometry property. It holds with high probability for random Gaussian measurements when their number is a constant multiple of the number of degrees of freedom of a rank-$r$ matrix ([[bhojanapalli2016global]], Section 2).
- **Matrix completion.** The measurements are entries, and the condition is that the observed entries are a random subset and that the target is incoherent, so that no row or column carries most of its mass. A deterministic pattern can fail even when the target is incoherent, which is the content of the failure below.

The two conditions are not interchangeable, and the page keeps them apart: the restricted isometry property is a statement about the measurement operator, while the matrix completion theorem needs the observation pattern to be random and the target to be incoherent, and it also adds a penalty on the rows of the factor.

## The smallest model that shows it

The smallest case is rank one with every entry observed, and it can be checked by hand. Take $Z^\star = z z^\top$ for a vector $z \in \mathbb{R}^{D}$ of norm one, and fit $Z = u u^\top$ for a vector $u \in \mathbb{R}^{D}$ to the squared loss

$$f(u) = \lVert u u^\top - z z^\top \rVert_{\mathrm{F}}^2 = \lVert u \rVert^4 - 2 (u^\top z)^2 + \lVert z \rVert^4 .$$

Its gradient is

$$\nabla f(u) = 4 \bigl( \lVert u \rVert^2 u - (u^\top z) z \bigr) ,$$

so a critical point is either $u = 0$ or a vector parallel to $z$ with $\lVert u \rVert = 1$, that is $u = \pm z$. At $u = \pm z$ the loss is zero, the global minimum. At $u = 0$ the Hessian is $-4 z z^\top$, which has a negative eigenvalue, so the origin is a saddle and not a local minimum. Every local minimum is therefore global.

The full set of measurements, with the measurement matrices rescaled by $D$ so that the average of the squared inner products is the squared Frobenius norm, satisfies the restricted isometry property with constant zero; this is the case of the theorem below in which nothing is missing. The theorem extends the conclusion to a partial set of linear measurements that satisfies the property with a constant below one fifth.

> [!notation]
> - $u$ — a factor of the rank-one target, a vector in $\mathbb{R}^{D}$.
> - $z$ — the vector with $Z^\star = z z^\top$, of norm one.

## Formal statement

The first theorem is for matrix sensing. It says that under the restricted isometry property, a local minimum of the factorized squared error is the target itself, for every target of rank at most the number of columns of the factor.

![[Every local minimum of the factorized matrix sensing objective is global under the restricted isometry property]]

The theorem is a statement about the value of the objective at a local minimum, and its conclusion is exact: the factorized matrix equals the target, not merely approximates it. It holds for a positive semidefinite target, which the source states as its setting, and it does not need the factor to be full rank or the initialization to be close to the target. The source's noisy version replaces the equality by a distance that shrinks as the number of measurements grows, and its version for approximately low-rank targets replaces it by a bound that grows with the distance of the target from its best rank-$r$ approximation ([[bhojanapalli2016global]], Theorems 3.1 and 3.4).

The second theorem is for matrix completion, where the measurements are entries rather than inner products with arbitrary matrices.

![[The regularized matrix completion objective has no spurious local minimum]]

The theorem needs three things beyond the factorization: the target is incoherent, the observed entries are a random subset with a probability of at least a constant times $\log^2 D / D$ times a polynomial in the incoherence and condition-number parameters, and the objective carries a penalty on the rows of the factor. The penalty vanishes on the factors that the theorem concludes are the only local minima, and it is what lets the proof exclude a local minimum whose factor has one very long row ([[ge2016matrix]], Section 5). The conclusion is again exact in the noiseless case: the factorized matrix is the target.

The same model has a landscape that is not benign for some observation patterns that are not random. The next result constructs such instances.

![[Some matrix completion instances have exponentially many spurious local minima in the factorized objective]]

The instances have a unique global solution, which a graph-theoretic algorithm finds in polynomial time, and the factorized objective has exponentially many local minima above it. The paper states that its instances satisfy the incoherence condition with a constant parameter ([[yalcin2021factorization]], Section 2.2), so the failure is not a failure of incoherence; the observation pattern is not a random subset, and the objective carries no penalty on the rows of the factor, which the completion theorem requires. The statement is an existence statement: it shows that the factorization can have spurious local minima, not that every instance outside the conditions of the positive theorems does.

The last statement is for a deeper factorization. A deep linear network is a product of weight matrices, and its squared loss is the loss of a matrix factorization with as many factors as the network has layers.

![[Every local minimum of a deep linear network is a global minimum]]

Its condition is on the training data rather than on a measurement operator: the input Gram matrix and the input-output cross-covariance have full rank, the output dimension does not exceed the input dimension, and the target covariance has distinct eigenvalues ([[kawaguchi2016deep]], Theorem 2.3). The theorem holds for every depth of at least two weight matrices and every width, and it says that the loss surface has no spurious local minimum; it does not say that gradient descent reaches a global minimum.

## Evidence and limits

The positive results are of two kinds, and the difference matters.

**Proved under a condition on the measurements.** The matrix sensing theorem is proved for every measurement operator that satisfies the restricted isometry property, and the property holds with high probability for random Gaussian measurements at the number of measurements that the degrees of freedom require ([[bhojanapalli2016global]], Section 2). The matrix completion theorem is proved with high probability over a random set of observed entries, when the observation probability is at least a constant times $\log^2 D / D$ times a polynomial in the incoherence and condition-number parameters ([[ge2016matrix]], Theorem 5.3). Neither theorem takes a limit in the size of the matrix: both are stated for a fixed side length, with a probability over the measurements.

**Proved under a condition on the data.** The deep linear theorem is proved for every depth and width, under full-rank data and distinct eigenvalues of the target covariance ([[kawaguchi2016deep]], Theorem 2.3). Its condition is not a condition on a measurement operator, and it does not follow from the matrix sensing theorem.

**Where it fails.** The constructed matrix completion instances have a unique global solution and exponentially many spurious local minima in the factorized objective ([[yalcin2021factorization]], Theorem 1 and Corollary 1). The construction is a deterministic observation pattern, and the paper proves that most gradient methods from a random initialization converge to a spurious local minimum with high probability in the rank-one case ([[yalcin2021factorization]], Theorem 4). This is the boundary of the positive results: the conditions on the observations in the matrix completion theorem are not cosmetic, and the restricted isometry property is not a property of every measurement operator.

What the page does not establish is as important as what it does. The matrix sensing and matrix completion theorems are for a positive semidefinite target. The matrix sensing theorem needs the restricted isometry property, which the constructed measurement operators of the counterexample do not satisfy; the matrix completion theorem needs random observations, an incoherent target and a penalty. The deep linear theorem needs full-rank data. None of the theorems is about a nonlinear network: the deep linear network is linear in its input, and the matrix factorization model has no nonlinearity at all. Whether a nonlinear network trained on data has a benign landscape is not a question this page answers, and the [[Spurious local minima]] page records what is known about it.

A benign landscape is also not a guarantee about a training run. The theorems say what the value of the objective is at a local minimum; they do not say that a first-order method reaches one, and they do not bound the time. The matrix completion theorem is used by its source, together with a separate result on perturbed gradient methods, to conclude that stochastic gradient descent from an arbitrary starting point reaches the target in polynomial time ([[ge2016matrix]], Theorem 1.2), and the matrix sensing theorem is used in the same way with a curvature bound at saddle points ([[bhojanapalli2016global]], Theorems 3.2 and 3.3). Those algorithmic conclusions need the extra curvature result, and they are not part of the statements on this page.

## Relation to other ideas

The page is the matrix-factorization case of [[Spurious local minima]], which states the general question and the results for networks. A benign landscape is the strongest form of the answer: not only are the bad local minima absent, but every local minimum is a solution. The algorithmic conclusions need a second property, a bound on the curvature at the points that are not global minima, which lets a perturbed method leave them; [[Critical points and saddle points]] is the page for it.

The same model carries the question of [[Implicit bias in matrix factorization]]: among the many matrices that fit an underdetermined problem, which one does gradient descent select? A benign landscape says nothing about that. It constrains the value of the loss at a local minimum, not which of the matrices that attain the value is reached. [[Matrix factorization]] is the model page for both.

The deep linear theorem is the case of the same phenomenon at depth greater than two, and [[Deep linear network]] is its model page. [[Loss landscape]] is the general page on the geometry of the objective, of which this page is one exactly solvable corner. The source of the matrix sensing theorem asks whether the restricted isometry property is necessary and answers only that without it there are instances with a spurious local minimum ([[bhojanapalli2016global]], Section 5). The source also presents the matrix factorization model as a first step toward understanding local search in deep networks ([[bhojanapalli2016global]], Section 6), and no result on this page is about a nonlinear network.
