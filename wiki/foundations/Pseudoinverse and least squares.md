---
type: foundation
aliases: [Pseudoinverse least squares, Ridgeless least squares]
summary: The minimum-norm solution of a linear system, written with the pseudoinverse, and the facts the rest of the wiki uses about it.
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> When the equations of least squares have no unique solution, the estimator is the one of smallest Euclidean norm: the least squares solution in the row space of the design matrix, written with the pseudoinverse. It is the limit of ridge regression as the penalty goes to zero, and the solution gradient descent from zero reaches.

**Pseudoinverse and least squares** is the linear algebra of least squares when the design matrix does not have full column rank: the equations $X\theta = y$ then have either no solution or infinitely many, and the wiki fixes one among them, the solution of smallest norm, by the formula $\hat\beta = (X^\top X)^{+} X^\top y$ with $(X^\top X)^{+}$ the pseudoinverse. The name says both halves of the matter: the pseudoinverse is the tool that writes the formula, and least squares is the problem it solves. This is the background mathematics of [[Linear regression]], where the choice falls on the minimum-norm solution whenever $X^\top X$ is singular — in particular when there are more parameters than samples — and the bias and variance limits explain the shape of its risk. Hastie et al. give the estimator, its pseudoinverse form, its limit from ridge regression and its bias and variance in Sections 2.1 to 2.3 of their paper [[hastie2022surprises]].

## Definition

The estimator and the formula that defines it are stated once in the wiki, as definitions, both from Section 2.2 of [[hastie2022surprises]].

![[Minimum-norm least squares estimator]]

![[Pseudoinverse]]

Two cases decide which solution is chosen. When $X$ has full column rank, which requires $p \le n$, the solution is unique and equals the ordinary least squares estimator $(X^\top X)^{-1} X^\top y$: the pseudoinverse is then the inverse. When $X$ has rank $n$, which requires $p \ge n$, the exact fits form an affine set of dimension $p - n$ when $p > n$, and the minimum-norm one is the unique exact fit that lies in the row space of $X$; it interpolates, reproducing every training label exactly, whatever noise the labels carry. The source states the estimator by the constrained problem, equation (4) of [[hastie2022surprises]], and gives the pseudoinverse form as the equivalent formula.

## Facts used in this wiki

**It is the limit of ridge regression.** The estimator is the limit of the ridge estimator as the penalty $\lambda$ goes to zero from above, which is why Hastie et al. call it *ridgeless* [[hastie2022surprises]]. The ridge estimator itself is defined in [[Ridge estimator]], in the Gram-matrix form that also makes sense for a zero or a negative penalty.

**It is what gradient descent from zero converges to.** With zero initialization and a small enough step size, every iterate of gradient descent on the least squares loss lies in the row space of $X$, and the limit is the unique least squares solution there: the minimum-norm one, as Proposition 1 of [[hastie2022surprises]] states.

![[Gradient descent from zero converges to the minimum-norm least squares solution]]

The zero initialization matters: a component of the starting vector in the null space of $X$ is never changed by any update, and would remain in the limit, so the limit is the minimum-norm solution only when the starting vector has no such component. This is a linear-algebra fact read off the update formula, not a statement of the source's: Proposition 1 of [[hastie2022surprises]] assumes the zero initialization and proves the convergence, without discussing what a nonzero initialization would give. The selection is an instance of [[Implicit bias of gradient descent]]: the objective does not prefer one exact fit to another, and the algorithm chooses anyway.

**Its bias and variance are in closed form.** For fixed training inputs the estimator is a linear function of the labels, so its [[out-of-sample prediction risk]] splits into a squared bias and a variance, and both are explicit in the design matrix, as Lemma 1 of [[hastie2022surprises]] gives.

![[Bias and variance of the minimum-norm least squares estimator]]

The bias is the part of the signal that the null space of $X$ keeps, measured in the metric of the input covariance: with full column rank the estimator is unbiased, and beyond it the row space misses part of $\beta$ and the bias appears [[hastie2022surprises]]. The variance is $\sigma^2/n$ times the trace of the pseudoinverse of the sample covariance $X^\top X / n$ against $\Sigma$; in the proportional limit the asymptotic risk diverges as $p/n$ approaches 1, the interpolation threshold [[hastie2022surprises]].

In the proportional limit, where the sample size and the number of parameters grow together with their ratio held fixed, these two terms have limits that are explicit functions of that ratio: the [[Asymptotic risk of minimum-norm least squares with isotropic features]], Theorem 1 of [[hastie2022surprises]]. That limit is the risk curve of [[Linear regression]], its peak at the interpolation threshold and its second descent.

## Where it is used

- [[Linear regression]] takes this page as a prerequisite: the estimator it analyses beyond the interpolation threshold is the one defined here, and the pseudoinverse formula is the one its pages write.
- [[Minimum-norm interpolation]] and [[Implicit bias of gradient descent]] use the selection: the algorithm, not the objective, picks the estimator, and the row-space argument of [[hastie2022surprises]] is the proof.
- [[Double descent]] is the phenomenon whose linear-model explanation is the risk limit computed from the bias and variance above [[hastie2022surprises]].
- [[Benign overfitting]] and [[overparameterization]] concern when the estimator that interpolates the noise nonetheless predicts well, a question that is about the same estimator.
- The planned pages [[Singular value decomposition]] and [[Marchenko-Pastur law]] carry the further linear algebra that the pseudoinverse and the sample covariance rest on; the spectrum of the design matrix is what the risk limit and the interpolation threshold are computed from [[hastie2022surprises]].