---
type: foundation
aliases: [Compressive sensing]
summary: "Recovering a sparse vector from few linear measurements: the restricted isometry conditions that make l1 minimization recover it, and the Gaussian measurement matrices that meet them."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A sparse signal can be recovered from fewer linear measurements than its dimension by minimizing the $\ell_1$ norm. When the measurement matrix nearly preserves the squared norm of every combination of a few columns, minimum $\ell_1$-norm recovery returns a sparse signal exactly, and with noise or approximate sparsity it is stable to the noise level and to the best sparse approximation error. Random Gaussian measurement matrices meet the condition with overwhelming probability once the sparsity is small enough compared with the number of measurements and the logarithm of the dimension.

**Compressed sensing** is the problem of recovering a vector from linear measurements when there are fewer measurements than coordinates of the vector and the vector is known to have few nonzero coordinates. The support of the vector is unknown, so the underdetermined linear system cannot be inverted directly; the sparsity is the extra information that makes recovery possible. The convex program that minimizes the $\ell_1$ norm of a candidate signal subject to the measurements is the central recovery method: it is a convex surrogate for minimizing the number of nonzero coordinates, whose direct solution is combinatorial ([[kutyniok2013theory]], Sections 1.1 to 1.3). The page states the deterministic conditions on the measurement matrix under which that program succeeds, the stable versions for noisy measurements and approximately sparse signals, and the random Gaussian matrices that satisfy the conditions ([[candes2006stable]]; [[kutyniok2013theory]]).

## Definition

The problem and the matrices that encode the measurements are defined once, in [[Compressed sensing (definition)]]. The target is written $\theta^\star$ in $\mathbb{R}^d$ and the measurements are $y = X\theta^\star$ with $X \in \mathbb{R}^{n \times d}$; the requirement that $\theta^\star$ have at most $r$ nonzero coordinates is the condition [[The target signal is r-sparse]].

![[Compressed sensing (definition)]]

Two recovery procedures occur in the statements below. With exact measurements the estimator minimizes the $\ell_1$ norm of a candidate among those that fit the data exactly: this is the [[Minimum l1-norm interpolator]], applied here with the design matrix $X$ and the measurements $y$. With noise whose Euclidean norm is at most a level, the exact constraint is relaxed to a bound on the residual: this is [[Basis pursuit with a noise bound]], the program `(P_2)` of [[candes2006stable]].

![[Basis pursuit with a noise bound]]

The design matrix $X$ used throughout the page is the wiki's scaled design matrix, with $n$ rows and $d$ columns. The source [[candes2006stable]] writes a measurement matrix with `n` rows and `m` columns and variance $1/n$ in its Gaussian example; multiplying that matrix and the measurements by $\sqrt{n}$ gives the design matrix and measurements used here and leaves the recovery problem unchanged. The normalization is recorded in each statement and definition so that the restricted isometry constants are those of the source.

## Facts used in this wiki

**Exact recovery from a deterministic condition.** If the target has at most $r$ nonzero coordinates and the design matrix nearly preserves the squared norm of every combination of at most $2r$ columns, with constant below $\sqrt{2} - 1$, then the minimum $\ell_1$-norm interpolator returns the target exactly. The condition is the [[Restricted isometry property of the design matrix]], and the exact-recovery statement is the following.

![[Minimum l1-norm interpolation recovers a sparse signal under the restricted isometry property]]

The condition controls only the design matrix, and the statement has no probability of failure: every matrix with the stated restricted isometry constant recovers every $r$-sparse target. It does not say that a particular matrix, such as a random Gaussian one, satisfies the condition; that is the last fact on this page. The same restricted isometry condition is used in the analysis of sparse linear regression, where it appears among the assumptions of results such as [[A diagonal linear network activates the coordinates of a sparse target in decreasing order of magnitude]].

**Stable recovery from noisy measurements.** When the measurements carry an unknown error of bounded Euclidean norm, the [[Bounded measurement noise|bounded noise condition]] is added to the target's sparsity. For noisy measurements the condition on the design matrix is stated on the constants of order $3r$ and $4r$: they satisfy the inequality of [[Restricted isometry property of the design matrix to order 4r]]. Under that condition, [[Basis pursuit with a noise bound]] recovers every $r$-sparse target up to a constant times the noise level.

![[Basis pursuit with a noise bound recovers a sparse signal to within the noise level]]

The same argument does not need the target to be sparse. For an arbitrary target, the recovery error is bounded by a constant times the noise level plus another constant times the error of the best $r$-sparse approximation of the target, measured in the $\ell_1$ norm and divided by $\sqrt{r}$.

![[Basis pursuit with a noise bound recovers an approximately sparse signal up to its best r-term approximation]]

In both noisy statements the constant depends only on the restricted isometry constant of order $4r$, not on the signal, its support, the dimension or the noise level. When the noise level is zero the first statement gives exact recovery of every $r$-sparse target, and the second says that the error is controlled by the tail of the target beyond its $r$ largest entries. The source reports the constants explicitly for two values of the restricted isometry constant ([[candes2006stable]], Theorem 1), and remarks that no method can improve fundamentally on the order of the noise level for arbitrary bounded perturbations.

**Random Gaussian measurements meet the condition.** The conditions above are deterministic. For random Gaussian measurement matrices they hold with overwhelming probability once the sparsity is bounded by a constant multiple of the number of measurements divided by the logarithm of the ratio of dimension to number of measurements.

![[Gaussian measurements satisfy the restricted isometry condition with high probability]]

The condition on the random design matrix is [[Gaussian measurement matrix]], whose entries are independent standard normal variables after the wiki's scaling. The source states the same conclusion for binary matrices and gives bounds for random Fourier rows and rows of an orthonormal matrix ([[candes2006stable]], Section 1.3); the statement on this page records only the Gaussian case. Together with the stable recovery theorem, this gives a guarantee for random Gaussian measurements on the event that the restricted isometry condition holds, and the probability of that event tends to one in the regime stated.

**Algorithms and the role of convexity.** The survey presents recovery methods in three families: convex optimization, greedy methods such as orthogonal matching pursuit, and combinatorial methods ([[kutyniok2013theory]], Section 5). The basis pursuit programs above are the convex optimization family. The survey also motivates why the $\ell_1$ norm is used: the shape of the $\ell_1$ ball promotes sparse solutions, while minimizing the number of nonzero entries directly is a combinatorial problem ([[kutyniok2013theory]], Section 1.3).

## Where it is used

- [[Minimum l1-norm interpolator]] and [[The minimum l1-norm interpolator has a triple descent]]: the same exact-fit estimator is the recovery procedure of this page, and it is studied in sparse linear regression with Gaussian inputs and more parameters than samples, where the question is its prediction risk rather than exact recovery of a fixed sparse target.
- [[Matrix sensing]] is the matrix analogue of compressed sensing: the unknown is a low-rank matrix, the measurements are linear inner products, and the convex estimator minimizes the nuclear norm. The matrix version of the restricted isometry condition and the recovery theorem are [[Restricted isometry property of the measurement operator]] and [[Nuclear norm minimization recovers a low-rank matrix under the restricted isometry property]].
- [[Sparse dictionary learning]] treats the unknown dictionary in which signals are sparse. Compressed sensing takes the signal's sparsity in the standard coordinates as known and asks for recovery from linear measurements; a sparsifying dictionary may be known in advance or learned from data, as the survey discusses in Section 2.3 ([[kutyniok2013theory]]).
- [[Restricted isometry property of the design matrix]] is the order-$2r$ condition used above, and it also appears in sparse regression and saddle-to-saddle analyses such as [[A diagonal linear network activates the coordinates of a sparse target in decreasing order of magnitude]].
