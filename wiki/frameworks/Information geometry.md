---
type: framework
summary: "The geometry of a parametric family of distributions, in which the Fisher information matrix is the metric and natural gradient descent is steepest descent."
home: "[[Frameworks]]"
prerequisites: ["[[Gradient descent]]", "[[Fisher information matrix]]"]
review: draft
---

> [!claim]
> A parametric model is a manifold whose metric is the Fisher information matrix, and natural gradient descent is steepest descent in that metric: exact for an infinitesimal step, invariant to reparameterization in the limit of small steps, and nearly degenerate in most directions for a wide random network.

**Information geometry** is the study of a parametric family of probability distributions as a Riemannian manifold. A point of the manifold is a distribution, a curve is a one-parameter family of distributions, and the metric is the [[Fisher information matrix]]. The framework's statements are local and exact: the Kullback-Leibler divergence between two nearby distributions is one half of the squared distance in the metric, the natural gradient is the direction of steepest descent under a constraint on that divergence, and the metric transforms in a fixed way under a change of the parameters. It produces no bound on a finite training run and no rate for a network; what it produces is the geometry in which the natural gradient is defined, and the properties that follow from that geometry.

The framework matters for deep learning because natural gradient methods, Kronecker-factored and unit-wise approximations of them, and the Fisher-Rao norm are all built on it. It also marks its own limit: in a wide random network the Fisher information is nearly degenerate in most directions, so the inverse that the natural gradient needs is unstable and the exact geometry does not by itself give a practical optimizer.

## The idea

### The model is a manifold

Fix a parametric model: a set of distributions, one for each value of the parameters $\theta \in \mathbb{R}^p$. Each $\theta$ is a point of the model, and a change of $\theta$ moves the distribution. The derivative of the log-density with respect to the parameters is the score, and the Fisher information matrix is the expected outer product of the score with itself:

![[Fisher information matrix]]

The matrix is positive semi-definite, and it is also the negative expected Hessian of the log-density with respect to the parameters ([[martens2020natural]], Section 5). It therefore defines a quadratic form on a change $\delta$ of the parameters: the number $\delta^\top F(\theta)\,\delta$ is the squared length of the change, measured in the model rather than in the parameter space. The parameter space with this quadratic form is a Riemannian manifold, and its metric is the Fisher information.

### The divergence is the local distance

The quantity that the metric approximates is the Kullback-Leibler divergence. For two nearby distributions of the model, the divergence from the new one to the old one is one half of the squared distance in the Fisher metric, to second order in the change of the parameters:

![[The Fisher information matrix is the Hessian of the Kullback-Leibler divergence]]

The divergence is not symmetric and does not satisfy the triangle inequality, so it is not a metric; its symmetric second-order part is. This is the precise sense in which the Fisher information is the geometry of the model: it is the metric that the divergence induces on infinitesimal changes, and the manifold is curved when the metric changes from point to point.

### The natural gradient

The gradient of an objective is the direction of steepest descent in the Euclidean metric of the parameter space. In the metric of the model, the steepest descent direction is the gradient premultiplied by the inverse of the Fisher information matrix, which is [[Natural gradient descent]]:

![[Natural gradient descent]]

That the negative natural gradient is the steepest descent direction in the space of distributions is the central computation of the framework. It is the direction that decreases the objective most per unit of Kullback-Leibler divergence from the current model, in the limit of an infinitesimal step:

![[The natural gradient is the steepest descent direction under a Kullback-Leibler constraint]]

The two directions coincide when the Fisher is a multiple of the identity, as it is when the parameters are the means of a Gaussian with a fixed covariance and the inputs are isotropic. In general they differ, and the difference is the whole content of the framework: the natural gradient follows the geometry of the model, and the ordinary gradient follows the geometry of the parameters.

## A worked example

The smallest model in which the geometry can be computed exactly is linear regression with Gaussian noise. The input is $x \in \mathbb{R}^d$, the label is $y \in \mathbb{R}$, the parameter is $\theta \in \mathbb{R}^d$, and the model assigns to the label the normal density with mean $x^\top \theta$ and variance $\sigma^2$:

$$q_\theta(y \mid x) = \frac{1}{\sqrt{2\pi\sigma^2}} \exp\left(-\frac{(y - x^\top \theta)^2}{2\sigma^2}\right) .$$

The score is

$$\nabla_\theta \log q_\theta(y \mid x) = \frac{y - x^\top \theta}{\sigma^2}\,x ,$$

and its outer product has expectation $\mathbb{E}[(y - x^\top \theta)^2]\,xx^\top / \sigma^4 = xx^\top / \sigma^2$ under the model, because the mean squared residual is $\sigma^2$. With the empirical distribution over the training inputs, the Fisher information matrix is therefore

$$F(\theta) = \frac{1}{n\sigma^2} \sum_{i=1}^n x_i x_i^\top = \frac{X^\top X}{n\sigma^2} ,$$

the sample covariance of the inputs divided by the noise variance. The negative log-likelihood is $\frac{1}{2\sigma^2}\lVert y - X\theta \rVert^2$ up to a constant, and its gradient is $-X^\top(y - X\theta)/\sigma^2$. The natural gradient is

$$F(\theta)^{-1}\nabla_\theta \mathcal{L}(\theta) = -\,n\,(X^\top X)^{-1} X^\top (y - X\theta) ,$$

which is $n$ times the least-squares direction: a natural gradient step of size $1/n$ reaches the least-squares solution $\theta = (X^\top X)^{-1}X^\top y$ in one step, when $X^\top X$ is invertible. The noise variance cancels between the metric and the gradient, because both carry it; what remains is the geometry of the design matrix.

The example is the smallest case of a general identity. For a Gaussian output the Fisher information matrix is the classical Gauss-Newton matrix up to the scale of the noise variance, and for an exponential family whose natural parameter is the network output it is the generalized Gauss-Newton matrix ([[The Fisher information matrix equals the generalized Gauss-Newton matrix for an exponential-family output]]).

Three things in the example are worth reading closely. First, the metric depends on the inputs and on the noise variance, not on the labels: it measures how a change of the parameters changes the distribution of the label, and that is a property of the model. Second, the natural gradient is a Newton step, not a gradient step, because the inverse of the design covariance removes the correlation between the coordinates. Third, the metric is constant in $\theta$ here, so the manifold is flat in this parameterization; the framework's statements are local, and a model whose metric changes with the parameters is curved.

## What it has explained

### Why the method does not depend on the parameterization

A change of the parameters that does not change the model should not change what the method does. The natural gradient has this property, in the limit of infinitesimal steps:

![[Natural gradient descent is invariant to reparameterization in the limit of small steps]]

The source proves that any curvature matrix that is an expectation of a Jacobian transpose times an inner matrix times the Jacobian, with the inner matrix parameterization invariant, transforms in the way that makes the path invariant; the Fisher is of this form, and the Hessian is not, except in certain special cases ([[martens2020natural]], Section 12.1). This is what the geometry explains: the natural gradient is a direction in the space of distributions, translated back to the parameters, so a reparameterization of the model changes the translation and not the direction. The invariance is exact only for infinitesimal steps; for a finite step the source bounds the difference by a term of order the square of the step size (Section 12).

### Why the natural gradient is a second-order method

For an exponential-family output, the Fisher information matrix is the generalized Gauss-Newton matrix, the first term of the decomposition of the Hessian of the loss:

![[The Fisher information matrix equals the generalized Gauss-Newton matrix for an exponential-family output]]

The generalized Gauss-Newton matrix is positive semi-definite and is the curvature of the loss in the output, with the curvature of the network itself dropped. Martens argues that this is why a natural gradient method behaves like a second-order method, with the Fisher in place of the Hessian, and why the positive semi-definiteness and the absence of cancellation between examples make it more robust to estimate from a subset of the data than the Hessian ([[martens2020natural]], Section 8.1). The source says that why methods based on the Fisher or the generalized Gauss-Newton matrix work better than Hessian-based ones in network training is an open question (Section 15).

### Why the Fisher of a wide network factorizes

A network with many units has a Fisher information matrix of the size of its parameter count, but the matrix is not arbitrary. In a wide random network it is block diagonal by unit, up to terms that vanish with the width:

![[The Fisher information of a wide random network is block diagonal by unit]]

This is the geometry behind the unit-wise and quasi-diagonal natural gradient methods: if the Fisher nearly factorizes over units, then a method that keeps only the unit blocks is an approximation of the natural gradient and not an arbitrary truncation. The source derives the unit-wise Fisher explicitly, as a diagonal matrix plus a rank-two correction, and gives its inverse explicitly, so that a unit needs no numerical matrix inversion ([[amari2018fisher]], Section 5). The same paper warns that the approximate block structure is not closed under inversion: the inverse of the approximation is not a good approximation of the inverse of the Fisher (Section 4, Remark).

## Relation to other ideas

The framework is the geometry behind [[Second-order and natural gradient methods]], which is the optimizer's view of the same objects: that page defines the Fisher and the natural gradient, gives the exact quadratic case, and describes Kronecker-factored approximate curvature. This page is the geometry that the definitions presuppose: what the metric is, why the natural gradient is the steepest descent direction, and what the metric does in a wide network.

The [[Kullback-Leibler divergence]] is the divergence whose second-order part is the metric; the [[Fisher information matrix]] is the metric tensor; [[Natural gradient descent]] is the steepest descent in it. A model whose Fisher is singular at the parameters that reproduce the truth is a [[Strictly singular model (definition)]], and that degeneracy is the premise of [[Singular learning theory]], which measures the volume of the near-degenerate directions with the learning coefficient rather than inverting the metric.

## Where it stops working

### The metric is nearly degenerate in most directions

The spectrum that the framework computes is that of a random network, not of a trained one. In a wide random network the eigenvalues of the Fisher information are not spread evenly: their mean is of order one over the width, while their largest value is of order the width.

![[The Fisher information of a wide random network has most eigenvalues near zero]]

The consequence is that the inverse amplifies the directions in which the model barely changes, and the natural gradient is unstable where the Fisher is nearly singular. The source concludes that the inversion of the Fisher would make the gradient very unstable, and that the choice of the damping term in the damped natural gradient is crucial to its performance in deep networks ([[karakida2019universal]], Section 5). A damped inverse is not the inverse of the metric, so the step it produces is not the exact steepest descent direction of the framework.

### The invariance is only approximate

The invariance of the natural gradient is a statement about the path in the limit of infinitesimal steps. A practical method takes a finite step, and the source says that the path is then only approximately invariant, with an error that depends on the curvature of the reparameterization and on the size of the step ([[martens2020natural]], Section 12). The geometry justifies the direction; it does not justify a particular step size or a particular discrete update.

### The metric is the model's, not the data's

The Fisher information is an expectation under the model's own distribution of the label. A training run can compute the empirical Fisher, which replaces that distribution by the observed labels; it is a different matrix, and the source gives a one-parameter quadratic on which a method preconditioned by the empirical Fisher fails to converge at a linear rate while the exact Fisher converges ([[martens2020natural]], Section 11.1). The empirical Fisher is discussed on [[Second-order and natural gradient methods]]; what matters here is that the geometry is a property of the model, and an estimate of it from data is not the same object.

### The exact object is too large, and the approximations are not it

The Fisher information matrix of a network is a $p \times p$ matrix, which is impractical to form, store or invert for a modern network; the source says so at the start ([[martens2020natural]], Section 1). The practical methods replace it by a diagonal, a block-diagonal matrix, a Kronecker factorization or a unit-wise approximation. Each is an approximation of the metric, and the framework gives no bound on the error of the step that results; the unit-wise result is a statement about the exact Fisher in a random network, not about a trained one ([[amari2018fisher]], Section 5).

### The statements are local

The expansion of the divergence is local, the invariance is a statement about infinitesimal steps, and the steepest descent direction is defined at a point. The framework does not say that a finite natural gradient step decreases the loss, and it gives no convergence rate for a network. The source's convergence theorems for stochastic second-order methods are for a convex quadratic objective ([[martens2020natural]], Section 14), and the spectrum of the Fisher in a wide network is computed at a random parameter vector, which the paper identifies with the initialization and not with a trained network ([[karakida2019universal]], Section 2.3). What the framework explains is the local geometry and the directions that follow from it; what it leaves open is the behaviour of a finite method on a real network.
