---
type: model
summary: "Recovering a low-rank matrix from linear measurements, a model of implicit bias."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A matrix of rank at most $r$ is recovered from $k$ linear measurements of it by a convex program, the matrix of smallest nuclear norm, once the measurements nearly preserve the norm of every low-rank matrix and $k$ is a constant multiple of the degrees of freedom, up to a logarithm in the size of the matrix; written through a factorization the same problem is non-convex, has no spurious local minimum for a positive semidefinite target under a restricted isometry condition on the measurements, and its gradient flow from a vanishing initialization selects a matrix of smallest nuclear norm when the measurement matrices commute and the limit exists and fits the measurements.

**Matrix sensing** is the problem of recovering a matrix of low rank from a number of linear measurements of it that is far smaller than the number of its entries. Each measurement is an inner product with a known matrix, so the data are $k$ numbers and the unknown is a matrix of $D_1 D_2$ entries constrained to rank at most $r$. It is the matrix analogue of compressed sensing: the low rank is what makes an underdetermined system solvable, and the theory asks how many measurements are needed and which method finds the matrix.

The model is also a model of implicit bias. The same measurements can be fitted by a convex program on the matrix or by gradient methods on a factorization of it, and the two are different problems with the same measurements to fit. What the factorization selects among the matrices that fit is the question of [[Implicit bias in matrix factorization]], and matrix sensing is where that question has a convex answer to compare against.

## Definition

The model is the one of [[Matrix sensing (definition)]].

![[Matrix sensing (definition)]]

> [!notation]
> - $U$, $V$ — the two factors of the matrix, with $M = UV^\top$ as in [[Matrix sensing (definition)]]; this page uses that convention throughout, and not the symmetric $Z = UU^\top$ of [[Matrix factorization regression]].
> - $M$ — the matrix being recovered, of size $D_1 \times D_2$; the label-noise results below write it as a product $M = UV^\top$ of two factors, except [[Label-noise SGD on a one-layer linear matrix model never recovers the target]], which trains $M$ directly.

The two sizes that matter are the number of measurements $k$ and the number of degrees of freedom of a matrix of rank at most $r$, which is $r(D_1 + D_2 - r)$. When $k$ is below that number, the measurements cannot determine a matrix of rank $r$ in general. The theory therefore asks how many measurements a method needs, and the guarantee it gives is a constant multiple of $r(D_1 + D_2)$, up to a logarithm in the size of the matrix ([[recht2010guaranteed]], Section 1).

Two methods are studied. [[Nuclear norm minimization (definition)]] is convex: it selects the matrix of smallest nuclear norm among those that reproduce the measurements. [[Matrix factorization regression]] writes the matrix as $Z = UU^\top$ and fits the factor by gradient methods, which is non-convex in $U$ even though the squared error is convex in $Z$. Their objectives are different, and so is the set of matrices that each returns; that difference is the subject of [[Matrix factorization]].

## Why theory uses it

- **The quantity that is minimized is not the quantity that is wanted.** The rank is not a convex function of the matrix, so the model asks whether a convex surrogate can stand in for it, and answers with the nuclear norm. The theory then has to say when the surrogate returns the matrix of minimum rank, which is what the recovery theorem does.
- **The selection of the non-convex method can be compared with a convex program.** The measurements are the same in both, and the question of which matrix the factorization reaches can be answered by comparing its limit with the solution of [[Nuclear norm minimization (definition)|nuclear norm minimization]], a convex problem with the same measurements. That is the comparison that the implicit-bias question of [[Matrix factorization]] is about.
- **The sample complexity is the one the degrees of freedom dictate.** A rank-$r$ matrix has $r(D_1 + D_2 - r)$ degrees of freedom, and the theory needs a constant multiple of $r(D_1 + D_2)$ measurements, up to a logarithm. That is the order of the degrees of freedom, and below it there is an infinite set of matrices of rank $r$ consistent with the measurements ([[recht2010guaranteed]], Section 6).
- **The measurement operator is a separate object.** The results are stated for every operator that satisfies a restricted isometry condition, and the condition is then verified for random ensembles. The model therefore separates the geometry of the measurements from the algorithm that uses them.

## What it reproduces

### The convex estimator returns the target

The first result is for the convex program. It says that when the measurements preserve the norm of every low-rank matrix to within a small constant, the matrix of smallest nuclear norm is the planted matrix itself.

![[Nuclear norm minimization recovers a low-rank matrix under the restricted isometry property]]

The conclusion is exact: the estimator returns the target, not an approximation of it. The theorem holds for a matrix of any shape, and the positive semidefinite case is one instance. Its condition is on the measurement operator alone, and the next result says which operators meet it.

### Random measurements suffice at a number of measurements proportional to the degrees of freedom

![[Nearly isometric random measurements satisfy the restricted isometry property at a number of measurements proportional to the degrees of freedom]]

The Gaussian ensemble is the example the source gives: measurement matrices with independent normal entries, scaled so that the squared norm of the measurements is the squared Frobenius norm of the matrix in expectation, are nearly isometric ([[recht2010guaranteed]], Section 4). The two theorems together therefore give a guarantee for nuclear norm minimization with random measurements: with probability at least one minus an exponential in $k$, the operator has the restricted isometry property once $k$ is a constant multiple of $r(D_1 + D_2) \log(D_1 D_2)$, and the recovery theorem then applies on that event. The source draws the two together in its introduction ([[recht2010guaranteed]], Section 1).

### The factorized objective has no spurious local minimum

The factorized version of the same problem is non-convex, and its landscape is the second thing the model reproduces.

![[Every local minimum of the factorized matrix sensing objective is global under the restricted isometry property]]

The theorem is about the value of the objective at a local minimum, and it does not say that a local search reaches one: it says that the landscape is not the obstruction. It holds for a positive semidefinite target and for the noiseless measurements of the model. The condition it needs is the restricted isometry property of order twice the rank with a constant below one fifth, in the form of the mean of the squared measurements ([[Restricted isometry property of the measurement operator]]); the recovery result above is stated in the sum form of [[Restricted isometry property of order six times the rank]] and the random-measurement result in the linear form of Definition 3.1 of [[recht2010guaranteed]], both of which differ from it in the scaling given to the measurement matrices and, for the linear form, in that the norm of the measurements is not squared.

### Local search recovers the target

The landscape result leaves open what an algorithm does. The next result closes that gap for one method, with a specific initialization and step size.

![[Procrustes Flow recovers a positive semidefinite low-rank matrix under the restricted isometry property]]

The initialization computes the leading $r$ singular vectors of a matrix, which the source notes is the expensive step of the method, and the refinement needs only matrix-vector products ([[tu2016lowrank]], Section 3.2). The rate is geometric, with a factor that depends on the condition number of the target, and the guarantee is for a positive semidefinite target.

### Gradient flow selects the minimum nuclear norm solution

The second question of the model is not whether a method recovers the target but which of the many matrices consistent with the measurements it selects, when the measurements do not determine the matrix. The answer is known in one case.

![[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]]

The statement is about the limit of gradient flow as the initialization goes to zero, and it assumes that the limit exists and fits the measurements. Its conclusion is that the limit is a solution of the convex program of [[Nuclear norm minimization (definition)]], so in the commuting case the non-convex parameterization selects a matrix that the convex estimator also returns.

### Label noise separates the two training algorithms

The selection question has a sharper answer for a second algorithm. On the same Gaussian measurements through a two-layer linear network, deterministic gradient descent from a large initialization and label-noise SGD from essentially any full-row-rank initialization do not reach the same place: the first converges to an interpolator fixed by the initialization that stays far from the target, and the second recovers the target to any fixed relative accuracy. The separation is a theorem, and, to the best of the source's knowledge, it is the first strict benefit of stochasticity to generalization proved for a two-layer linear network ([[stephanovitch2026label]], Theorem 1):

![[Label-noise SGD recovers a low-rank matrix that gradient descent does not]]

The deterministic branch is the statement about what large-initialized training selects: the endpoint approaches the interpolator of the linearized model determined by the initialization, which stays far from the target:

![[Gradient descent on a large-initialized matrix factorization selects the linearized interpolator]]

The noise branch is carried by a flow. On the slow time scale set by the step size, as the step size goes to zero and under the regularity conditions the source verifies in its Appendix D, the iterates follow the sharpness flow on the interpolation manifold, and that flow's product converges to the target from any full-row-rank start, on the source's high-probability Gaussian sensing event:

![[The sharpness flow of label noise reaches the target of matrix sensing]]

The separation needs the two-layer parameterization: on the same measurements, label-noise SGD applied directly to the matrix, with no factorization, never gets closer than a fixed fraction of the initial distance, at any step size:

![[Label-noise SGD on a one-layer linear matrix model never recovers the target]]

## What it leaves out

- **The measurements are noiseless.** Both recovery theorems are stated for exact measurements, and the source of the convex result says that its results address only the noiseless case and leaves the behaviour under noise open ([[recht2010guaranteed]], Section 7). The landscape theorem shown here is the noiseless one of its source; the noisy version replaces the equality by a bound that shrinks as the number of measurements grows, and is not stated on this page.
- **The condition on the measurements is not checkable in general.** The restricted isometry property is a condition on every low-rank matrix at once, and the source says that it is at least as hard to check as the problem it certifies ([[recht2010guaranteed]], Section 1). The results say nothing about an operator outside it, and the conditions are not cosmetic: [[Benign landscapes in matrix factorization]] records matrix completion instances, with a deterministic pattern of observed entries, in which the factorized objective has exponentially many spurious local minima.
- **The target is a matrix, not a network.** The model has no nonlinearity and no features to learn. A theorem about it is not a theorem about a deep network, and the model says nothing about feature learning or about the geometry of a network's loss surface beyond the factorization itself.
- **The implicit bias is a limit, not a run.** The statement about the selected solution takes the initialization to zero and the training time to infinity, assumes that the limit exists and fits the measurements, and is proved only when the measurement matrices commute. The choice of step size and initialization affects which solution gradient descent converges to, and the minimum-nuclear-norm conclusion is stated only in the limit of a small enough step size and an initialization approaching zero ([[gunasekar2017implicit]], Sections 2 and 3).
- **The constants are not optimized.** The recovery theorems need a constant below one tenth, which the numerical experiments of the source find to be conservative: the source reports a sharp transition to perfect recovery at about twice the number of degrees of freedom, fewer measurements than the analysis guarantees ([[recht2010guaranteed]], Section 6).

## See also

- [[Matrix factorization]] for the factorization model and its implicit-bias question, and [[Benign landscapes in matrix factorization]] for the landscape results on this and the related models.
- [[Matrix completion (definition)]] for the special case in which the measurements are entries of the matrix.
- [[Restricted isometry property of the measurement operator]] for the condition in the form in which the landscape theorem uses it.
