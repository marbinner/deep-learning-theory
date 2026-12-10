---
type: concept
summary: Newton's method, natural gradient descent and their practical approximations, which rescale the gradient by a curvature matrix instead of a scalar learning rate.
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent]]", "[[Stochastic gradient descent]]"]
frameworks: []
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> Second-order methods replace the scalar learning rate with a matrix that measures curvature: Newton's method uses the Hessian, natural gradient descent uses the Fisher information matrix, and practical methods approximate one of the two. On a strongly convex quadratic, one Newton step reaches the minimizer; on a deep network the curvature matrix is too large to form and too uncertain to trust, so the practical approximations are judged by experiments rather than by a theorem.

**Second-order and natural gradient methods** are the optimization methods that rescale the gradient by a matrix rather than by a scalar learning rate. The matrix is a curvature: the Hessian of the training objective for Newton's method, the Fisher information matrix of the model for natural gradient descent, or an approximation of one of them for the methods that are used on networks. They sit in the [[Optimization]] hub beside [[Gradient descent]] and [[Stochastic gradient descent]], and they answer a question those methods leave open: a first-order step treats every direction in parameter space the same, however differently the loss curves in each.

The exact methods have a clean theory. Newton's method is one step on a strongly convex quadratic and converges quickly near a minimum with a positive-definite Hessian ([[bottou2018optimization]], Section 6); natural gradient descent is the steepest descent in the space of model distributions rather than in the space of parameters ([[bottou2018optimization]], Section 6.4). Neither is practical for a network with millions of parameters: the Hessian and the Fisher are matrices of that size, they change along the trajectory, and the Hessian need not be positive definite. This page covers the exact methods, the Fisher that natural gradient uses, and one approximation, Kronecker-factored approximate curvature, that is cheap enough to run and has been measured on deep autoencoders.

## Intuition

A gradient step moves every coordinate by the same multiple of the gradient. When the loss rises steeply in one direction and slowly in another, that step is too large across the steep direction and too small along the flat one, so the iterate oscillates across the valley and the flat direction sets the rate. A second-order step rescales each direction by its curvature: it takes a small step where the loss rises fast and a large step where it rises slowly. On a quadratic this removes the oscillation entirely, because the inverse Hessian turns the quadratic into a sphere.

The price is the matrix. The Hessian is $p \times p$ and has to be formed, stored and inverted, which is impossible for a network with millions of parameters. It can also be indefinite away from a minimum, so the Newton step may not point downhill. The Fisher information matrix has the same size, and it is positive semidefinite, which makes it a safer curvature matrix, though it is not necessarily positive definite ([[bottou2018optimization]], Section 6.4). It is also an expectation over the model, which a finite sample can only estimate. The practical methods differ in how they trade the accuracy of the matrix against the cost of computing and inverting it: a diagonal, a block-diagonal, a Kronecker factorization, a low-rank factor, or a matrix-vector product inside a conjugate-gradient solve.

## The smallest model that shows it

The smallest model is a two-dimensional quadratic,

$$\mathcal{L}(\theta) = \tfrac{1}{2} \lambda_{\min} \theta_1^2 + \tfrac{1}{2} \lambda_{\max} \theta_2^2,$$

with $0 < \lambda_{\min} \le \lambda_{\max}$ the two curvatures and condition number the ratio $\lambda_{\max} / \lambda_{\min}$. On this objective [[Gradient descent|gradient descent]] generally needs many iterations to approach the minimizer, and the flatter direction sets the slow rate, so a large ratio of curvatures makes it slower ([[bottou2018optimization]], Section 6). Newton's method multiplies the gradient by the inverse Hessian, whose entries are the reciprocals of the two curvatures, and reaches the bottom in one step. The rate no longer depends on the ratio of the curvatures because the step has removed it.

This is the whole content of the one-step result, and it is deliberately trivial: the Hessian is constant and positive definite, the objective is exactly quadratic, and there is no noise. It shows what a curvature matrix buys when it is exact. It says nothing about a network, where the Hessian is not constant, is not positive definite away from a minimum, and changes along the trajectory.

## Formal statement

The exact second-order iteration is Newton's method:

![[Newton's method]]

On a strongly convex quadratic it terminates after one step, from any starting point:

![[Newton's method reaches the minimizer of a positive-definite quadratic in one step]]

That is the ideal the other methods approximate. Natural gradient descent uses a different curvature matrix, the Fisher information matrix of the model rather than the Hessian of the objective:

![[Fisher information matrix]]

The Fisher is the expected outer product of the gradient of the log likelihood, with the label drawn from the model. It measures how the model distribution changes when the parameters move, and it is positive semidefinite by construction. The natural-gradient step is the same preconditioned form as the Newton step, with the Fisher in place of the Hessian:

![[Natural gradient descent]]

For a network the Fisher is a $p \times p$ matrix and cannot be inverted directly. Kronecker-factored approximate curvature is one way to make the step cheap: it approximates each layer's block of the Fisher by a Kronecker product of two smaller matrices and then approximates the inverse as block-diagonal or block-tridiagonal.

![[Kronecker-factored approximate curvature]]

The evidence that this approximation is worth its cost is an experiment on three deep autoencoders:

![[K-FAC trains deep autoencoders faster than SGD with momentum]]

## Evidence and limits

The one-step result is a statement about a quadratic and not about a network. On a non-quadratic objective the Newton step minimizes the local quadratic model, not the objective, and the iterate moves to the minimum of that model; the step is useful because it is a good local model, not because it finishes the problem. Away from a minimum the Hessian can have negative eigenvalues, so the Newton system may have no solution or its solution may not be a descent direction, and a practical method modifies the matrix before inverting it.

The Fisher avoids the indefiniteness but not the size. It is an expectation over the model distribution, so the matrix a finite sample can compute is an estimate; the natural-gradient step is a preconditioned gradient step with that estimate. The source of the definition writes the matrix with the empirical distribution over the training inputs in place of the true input distribution, which is the version a training run can compute.

K-FAC is an approximation of an approximation. The Kronecker factorization replaces an expectation of a product by a product of expectations, and [[martens2015optimizing]] says that this is a major approximation which is unlikely to become exact under any realistic assumptions. The inverse is then assumed block-diagonal or block-tridiagonal. The paper bounds the error of the Kronecker factorization by cumulants of the layer statistics, but gives no bound on the error of the natural-gradient step that results from either approximation. What the paper reports is a measurement on three deep-autoencoder benchmarks: with its momentum technique and an increasing mini-batch, K-FAC made orders of magnitude more progress per iteration than a tuned SGD with momentum, and more progress per second; without the momentum technique it was not significantly faster. The paper reports no image-classification benchmark comparison; its only classification experiment is the small MNIST demonstration in Figure 2, which compares the exact and approximate Fisher rather than optimizers. It reports no convolutional or recurrent architecture and no experimental comparison with Hessian-free optimization, and it measures training reconstruction error rather than held-out error. The result is evidence that the approximation can pay off in that setting, not a guarantee that it does on a deep network in general.

A further limit comes from what "the Fisher" is computed from. The definition above draws the label from the model. A common practical substitute is the sum of outer products of the gradients of the log likelihood at the observed labels; [[kunstner2019limitations]] calls this the empirical Fisher, defines it separately from the Fisher, and examines when the two approach each other (Section 3.2). The page does not give a convergence rate for natural gradient descent on a network of its own: what is shown here is the definition, the exact quadratic case, and one measured approximation.

## Relation to other ideas

- [[Gradient descent]] is the first-order method that second-order methods rescale; its step is the special case of a preconditioner proportional to the identity.
- Quasi-Newton methods build an approximation of the inverse Hessian from successive gradient differences, and Gauss-Newton methods approximate the Hessian by a second-moment matrix of the model Jacobian ([[bottou2018optimization]], Sections 6.2–6.3). Hessian-free methods solve the Newton system with conjugate gradient using Hessian-vector products (Section 6.1).
- [[Stochastic gradient descent]] is the setting in which natural gradient and K-FAC are used, and [[Preconditioned stochastic gradient descent]] is the general form of their update.
- [[Hessian spectrum]] and [[Sharpness]] describe the curvature that these methods respond to: a trained network's Hessian has a bulk of small eigenvalues and a few large outliers, and an approximation that keeps only a diagonal or a few blocks captures part of that spectrum.
- [[Adaptive gradient methods]] rescale each coordinate by a diagonal matrix built from the gradient's own statistics, with a per-coordinate step size instead of a full matrix; this is not in general a curvature approximation ([[bottou2018optimization]], Section 6.5; [[kunstner2019limitations]], Section 5).
- [[kunstner2019limitations]] studies the empirical Fisher as an approximation to the Fisher and the conditions under which the approximation is justified.
- [[Weight decay]] is a penalty on the parameters, not a curvature; it changes the Hessian by adding a multiple of the identity, and a second-order method sees that change.

The page is `partial`: the exact methods are understood, the Fisher is defined and used, and the practical approximation is measured in one family of experiments, but there is no theorem that it accelerates training on a deep network, and no improved rate for natural gradient descent in the stochastic setting: a stochastic method of this form converges at best sublinearly, whatever its scaling matrix, and second-order information improves the constant of that rate ([[bottou2018optimization]], Section 6 and Section 6.2.1).