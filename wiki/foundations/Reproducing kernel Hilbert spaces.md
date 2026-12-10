---
type: foundation
aliases: [RKHS, Reproducing kernel Hilbert space]
summary: "The function spaces in which kernel methods live: Hilbert spaces of functions whose inner product reproduces evaluation at every point."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> A reproducing kernel Hilbert space is a Hilbert space of functions in which evaluation at every point is bounded, and every symmetric positive semi-definite kernel is the kernel of exactly one such space. Kernel methods are computations in these spaces, and the representer theorem places the optimizer of an empirical risk in the span of the kernel at the training inputs, one coefficient per example; for the squared error with a ridge penalty those coefficients solve a linear system whose size is the number of training examples.

**Reproducing kernel Hilbert spaces** are the function spaces in which [[Kernel methods|kernel methods]] live. A kernel $K(x, x')$ is a symmetric positive semi-definite function of two inputs, and it gives a space $\mathcal{H}$ of functions in which the value of $f$ at $x$ is the inner product of $f$ with the function $K(x, \cdot)$ ([[manton2015primer]], Definitions 4.2.1 and 4.2.2). That single identity, the reproducing property, makes the space a Hilbert space with a coordinate system: the functions $K(x, \cdot)$ are the coordinates, and the kernel is their Gram matrix. The space may be infinite dimensional, as it is for the Gaussian kernel: the source maps the points of $\mathbb{R}^d$ into an infinite-dimensional space with that kernel ([[manton2015primer]], Section 5.2), and [[Random features model (definition)|random features]] approximate the space with finitely many features.

The spaces matter because the estimators of the wiki are defined in them. [[Kernel ridge regression (definition)|Kernel ridge regression]] is ridge regression with the penalty written as the squared norm in $\mathcal{H}$; the [[Neural tangent kernel]] is the kernel of a wide network in the lazy regime, and [[Gradient flow on a network follows kernel gradient descent with its tangent kernel|the outputs of the network on the training inputs evolve under that kernel]]; and [[Gaussian processes]] have covariance functions that are kernels, with the space as the Cameron–Martin space of the process ([[manton2015primer]], Section 7.2). The three facts below are what the rest of the wiki takes from the theory.

## Definition

![[Reproducing kernel Hilbert space (definition)]]

The defining condition is that evaluation is bounded, and it is not automatic for a space of functions. The source's Example 3.3.1 exhibits a sequence of continuous functions on $[0,1]$ whose norm tends to zero while their value at one point diverges, so the norm of that space does not control pointwise values. The space $L_2[0,1]$ is worse for a different reason: its elements are equivalence classes of functions that may differ on sets of measure zero, so pointwise evaluation has no meaning there at all ([[manton2015primer]], Section 4.1). In a reproducing kernel Hilbert space, by contrast, $|f(x)| \le c_x \lVert f \rVert_{\mathcal{H}}$, so a sequence that converges in the norm converges at every point. This is what makes the elements functions and not classes, and it is exactly the condition that a representer $K(x, \cdot)$ of evaluation exists.

The kernel is unique, and the space is the completion of the span of its sections: every $f \in \mathcal{H}$ is a limit of finite combinations of the functions $K(x, \cdot)$ ([[manton2015primer]], Section 4.4). A kernel therefore determines its space completely, which is the content of the first fact below.

## The smallest example

The source begins with the finite-dimensional case: a subspace of $\mathbb{R}^d$ with an inner product, whose elements are functions of their $d$ coordinates, is a reproducing kernel Hilbert space, because it is finite dimensional and evaluation is bounded ([[manton2015primer]], Section 4.2). The linear kernel is the same construction with the index set taken to be all of $\mathbb{R}^d$: the space is $\mathcal{H} = \mathbb{R}^d$ with the Euclidean inner product, the functions are $f(x) = f^\top x$, the kernel is $K(x, x') = x^\top x'$, and the kernel section $K(x, \cdot)$ is the vector $x$ itself. Evaluation is bounded by the Cauchy–Schwarz inequality, with $c_x = \lVert x \rVert$. The source's Example 2.1.2 is the case of a finite index set: there the inner product is given by a symmetric positive definite matrix `Q`, and the kernel is the matrix inverse of `Q`, so with `Q` the identity the kernel is the identity matrix, whose sections are the standard basis vectors, and not the linear kernel. The linear kernel above instead takes the index set to be all of $\mathbb{R}^d$, which the source allows because the index set of its Definition 4.2.1 is arbitrary. The source writes `n` for the dimension of the space; this page writes $d$, as the wiki does.

The example shows what the abstract definition adds. A finite-dimensional space needs no completion and no kernel to describe it, but the same formulas — the kernel section as a vector, evaluation as an inner product, the norm as a quadratic form — are the ones that the source uses when it maps $\mathbb{R}^d$ into an infinite-dimensional space with the Gaussian kernel, where the kernel section is a Gaussian function centred at the input ([[manton2015primer]], Section 5.2).

## Facts used in this wiki

The first fact is that a kernel and a space determine each other, so a result can name a kernel and then speak of its space without constructing it ([[manton2015primer]], Section 4.4).

![[Every positive semi-definite kernel is the kernel of a unique reproducing kernel Hilbert space]]

The theorem is what makes a kernel an object of its own. It also says that the kernel of a space is symmetric and positive semi-definite, which is why the wiki's notation defines a kernel as such a function; the converse is the half that needs proof, and the construction completes the span of the kernel sections in the inner product that the kernel gives them ([[manton2015primer]], Section 4.4).

The second fact is the reduction that makes a fit in an infinite-dimensional space computable ([[manton2015primer]], Section 9.6).

![[The minimizer of a regularized empirical risk is a combination of the kernel at the training inputs]]

The minimizer lies in the span of the kernel at the training inputs whatever the dimension of the space, so the fit is described by $n$ coefficients and the penalty becomes a finite quadratic form. The price is that the linear system is $n \times n$ and its solution costs $O(n^3)$ operations; the benefit is that the dimension of $\mathcal{H}$ never enters, which is why kernel ridge regression is used with spaces of infinite dimension. The third fact writes that penalty explicitly ([[manton2015primer]], Eq. (4.4) and Section 4.6.2).

![[The squared RKHS norm is a quadratic form in the coefficients of the kernel sections]]

The quadratic form is positive semi-definite because it is a squared norm, and the source uses the identity in Section 4.6.2 to decide when the Gram matrix is invertible ([[manton2015primer]], Section 4.6.2). For $\lambda > 0$ the matrix $K(X, X) + \lambda I_n$ is positive definite, so the system of the second fact has one solution, and $\lambda$ sets how strongly the norm of the fit is penalized; the source introduces the penalty for exactly this reason, to constrain the function with the norm of the space, and writes it as the quadratic form $\lambda \alpha^\top K_x \alpha$ ([[manton2015primer]], Eq. (9.114)).

## What the definition does not say

- **The kernel is chosen, not learned.** The definition takes $K$ as given and says nothing about the data; the space is fixed before the sample is seen. [[Kernel methods]] draws the consequence: a statement in this framework is about what a fixed space of functions can learn from $n$ samples, and not about a representation that training changes.
- **Membership in the space is a condition on the target.** The Gaussian kernel is universal: its space is dense in the continuous functions that vanish at infinity, so its functions approximate any continuous target on a compact set ([[manton2015primer]], Section 8.4). Density is approximation, not membership. A target outside the space is not an element of it, so the norm that the penalty measures is not defined for it; the [[Target in the Gaussian-kernel RKHS|assumption that the target lies in the Gaussian-kernel space]] is what gives the risk bounds of that setting a finite quantity to carry.
- **The reduction is stated for one objective.** The second fact is the squared error with a ridge penalty, as the source states it in Section 9.6; it is not a statement about other losses. The wiki uses it where the objective has that form, as in [[Kernel ridge regression (definition)|kernel ridge regression]].
- **The space is real-valued here.** The definition and the statements above are for real-valued functions. Complex spaces have a conjugate symmetry in place of symmetry; the source treats them in Section 2.5 and this page does not use them.

## Where it is used

- [[Kernel ridge regression (definition)]] is the estimator defined by the penalty in $\mathcal{H}$, and the second fact is what turns its minimization into a linear system in the Gram matrix.
- [[Kernel methods]] is the framework built on these spaces: its risk formulas are written in the eigenvalues of the kernel and the expansion of the target in its eigenfunctions, and its limits are the limits of a fixed space.
- [[Neural tangent kernel]] is the kernel of a wide network in the lazy regime. [[Gradient flow on a network follows kernel gradient descent with its tangent kernel]] gives the evolution of the outputs of a network on the training inputs under that kernel, and the kernel is fixed in the limit, which is where the results of kernel methods apply.
- [[Gaussian processes]] take the kernel as a covariance function, and the space of the kernel is the Cameron–Martin space of the process ([[manton2015primer]], Section 7.2).
- [[Gaussian-kernel RKHS]] is the space of the Gaussian kernel, the limit of the [[Random features model (definition)|random features model]] as the number of features grows.
