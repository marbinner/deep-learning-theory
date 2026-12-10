---
type: framework
summary: "A non-linear feature map can be replaced by a matched Gaussian model without changing the asymptotic error."
home: "[[Frameworks]]"
prerequisites: ["[[Random features model]]", "[[High-dimensional asymptotics]]"]
models: ["[[Random features model]]"]
review: draft
---

> [!claim]
> In the proportional limit, a random features model with a non-linear activation has the same training error and the same test error as a Gaussian model whose features match its first two moments, so a non-linear high-dimensional problem can be analysed as a linear one in Gaussian data; for a convex loss, a strongly convex penalty, an odd activation with bounded first three derivatives and independent Gaussian feature columns this is a theorem.

The **Gaussian equivalence** is a universality statement about models that are linear in their features. Take the [[Random features model]], whose feature vector is an activation applied to the projections of the input on a frozen first layer. Its coordinates are non-linear functions of the input, and they are strongly dependent, because they are all functions of the same $d$ numbers. The statement is that, in the limit in which the number of samples, the input dimension and the number of features grow in proportion, none of that matters for the training error or for the test error: a Gaussian feature vector with the same first two moments gives the same two numbers ([[hu2022universality]]). It is an exact limit and not a bound, and it is the step that turns a non-linear high-dimensional problem into a linear one with Gaussian data, where random matrix theory applies ([[mei2022generalization]]) and where Gaussian min-max theorems and the replica method apply ([[hu2022universality]], Section I-B).

## The idea

### The surrogate

Write the feature vector of training input $x_t$ as $r_t = \varphi(u_t)$, where $u_t$ collects the projections of the input on the first-layer weights, in the normalization that makes each of them of order one, and $\varphi$ acts on each entry. Each coordinate of $r_t$ is a non-linear function of one projection, and the coordinates are dependent: they are functions of the same $d$ numbers.

![[Gaussian surrogate model]]

The surrogate keeps three things of the activation and throws the rest away: its mean, its linear part and the variance of what is left. Everything above the linear part becomes independent Gaussian noise with the matching variance. The two feature vectors therefore have the same mean and, up to the terms of second and higher order in the inner products of the first-layer weights, the same covariance.

The reason the first two moments are enough is an expansion in Hermite polynomials. For an odd activation the mean vanishes, and the covariance of two coordinates of $r_t$ is $\mu_1^2\, \mathbb{E}[u_{tj}u_{tl}]$ to leading order, plus $\mu_2^2$ on the diagonal. The projections on two different weights are nearly uncorrelated, $\mathbb{E}[u_{tj}u_{tl}] = O(1/\sqrt{d})$ for $j \ne l$, so the higher terms of the expansion are smaller by a factor of $1/\sqrt{d}$, and the surrogate's covariance is the same to leading order ([[mei2022generalization]], Section 7).

### Why the errors agree, and not only the features

A model that is linear in its features depends on the feature matrix only through the projections $r_t^\top a/\sqrt{m}$ for the coefficient vector $a$ that it considers. A central limit theorem for these projections, at a fixed $a$, is where the proof begins ([[hu2022universality]], Eq. (17)).

The limit theorem alone is not enough, and the source says why: the errors are complicated functionals of the solution of the optimization problem, and the two models have two different optimal vectors, so comparing the errors means comparing those vectors as well as the two feature matrices ([[hu2022universality]], Section I-D). The proof adds a leave-one-out analysis of the optimization to the central limit theorem.

![[Gaussian equivalence (definition)]]

### What it does not say

It does not say that the two fitted predictors agree, or that the coefficients are close: only the optimal value of the objective and the test error agree in the limit ([[hu2022universality]], Section I-D). It is not a statement about a trained network either, because the first layer is frozen in both models, so nothing in the equivalence is learned.

## A worked example

Ridge regression on random features is the case in which the limit is known twice: once directly, by random matrix theory, and once through the Gaussian surrogate ([[mei2022generalization]]).

![[Asymptotic test error of random features ridge regression]]

![[The Gaussian covariates model has the same test error as random features]]

The second theorem is the equivalence itself for this model: the surrogate, which is linear in Gaussian covariates, has the same test error as the random features model. The limit is explicit, and it depends on the ratios $\psi_1$ and $\psi_2$, on $\zeta = \mu_1/\mu_\star$, the ratio of the linear part of the activation to the rest (written $\mu_1^2/\mu_\star^2$ in the theorem), on the signal-to-noise ratio $F_1^2/\sigma^2$, and on the rescaled penalty $\lambda/\mu_\star^2$; for a small penalty it has a peak at $m = n$ ([[mei2022generalization]]).

For this model the equivalence is not needed to get the answer, because the random features case is solved directly, and the surrogate is constructed from that proof rather than the other way round. What the surrogate adds is a model in which the covariates are jointly Gaussian, whose test error is given by the same formula as the random features model, and in which the activation enters only through its mean, its linear part and the size of what is left, $\mu_0$, $\mu_1$ and $\mu_\star$ ([[mei2022generalization]], Section 7).

## The statement

The general form is the pair of theorems below. What they add to the worked example is that the loss need not be quadratic: for the squared loss the exact limit follows from random matrix theory, while for a general convex loss there is no closed form; the Gaussian model is what makes the problem analysable, but its limit is stated through the derivatives at zero of the limit of the optimal value of its own perturbed objective per sample, not in closed form. The two theorems say that the random features model and its surrogate have the same training error and the same generalization error, so the logistic loss and the smoothed hinge loss are covered under their conditions ([[hu2022universality]]).

![[Gaussian equivalence of the training error of random features]]

![[Gaussian equivalence of the generalization error of random features]]

The conditions are those of one proof, and the section "Where it stops working" says where each of them binds. The second theorem needs one condition more than the first, a regularity condition on the surrogate's own limit, which its note states.

## What it has explained

### Learning curves from the replica method

The same reduction is the step by which the replica method computes learning curves when the features are not Gaussian. [[gerace2021generalisation]] derive the generalisation error of a generalized linear model on data generated by a one-layer network, which covers random features and the [[Hidden manifold model]], and their formula is the one the reduction gives: the label's pre-activation and the prediction's pre-activation are jointly Gaussian, with a covariance fixed by the first two moments of the activation and by the solution of their saddle-point equations. The derivation is heuristic, and the paper says that proving its formula in that generality remains open.

### Kernels

For kernel methods the same idea appears as the [[Gaussian design ansatz]]: the eigenfunctions of the kernel are Gaussian, or the expected risk is unchanged when they are replaced by Gaussian ones. The closed-form risk estimates of kernel regression rest on that assumption.

## Where it stops working

### The limit is asymptotic and gives no rate

The theorem is a statement about a limit in which $n$, $d$ and $m$ grow together with $n/d$ and $m/d$ fixed ([[hu2022universality]], Assumption (A.2)). It gives, at each finite $m$, a bound on the probability that one error is far from a constant, in terms of the probability that the other is, and that bound vanishes as a power of $\log m$ divided by $\sqrt{m}$; but it gives no bound on the distance between the two errors at a given size: it does not say how close they are, only that they converge to the same constant.

### The conditions are those of one proof

The theorem needs an odd activation with bounded first three derivatives, a Gaussian feature matrix, a convex loss with a bounded third derivative and a strongly convex penalty ([[hu2022universality]]). The oddness of the activation and the Gaussian feature matrix are limitations of the proof rather than of the phenomenon, and the paper says so: it reports that the equivalence is expected for general activations, that the Gaussian columns could be replaced by sub-Gaussian ones, and that it expects deterministic feature matrices to work, and it proves none of these. It does not say the same of the convexity of the loss or the strong convexity of the penalty. The rectifier, the activation of practice, is not odd.

### Not for a trained network, and not for a general feature matrix

Nothing here is about features that move. The first layer is frozen in both models, so the equivalence says nothing about a network trained by gradient descent, and the [[Random features model]] is the model it is stated for. For a feature matrix that is not Gaussian the equivalence is not covered by the theorem of [[hu2022universality]]: [[gerace2021generalisation]] state it for matrices that satisfy a balance condition and derive the learning curve by the replica method, which is not a proof.

### The loss must be convex

The proof compares the optimal values of two convex objectives, and it uses their convexity ([[hu2022universality]]). The source requires a convex loss and a strongly convex penalty, and does not establish the equivalence for a non-convex one. The replica derivation likewise assumes replica symmetry, which the paper says may fail for a non-convex loss ([[gerace2021generalisation]]).

## Relation to other ideas

The equivalence belongs to [[High-dimensional asymptotics]], the proportional regime in which samples, dimension and parameters grow together, and it is what lets [[Random matrix theory]] and the [[Replica method]] reach models that are non-linear in their inputs. Its most direct use is the [[Random features model]], where it turns the non-linear model into a linear one and yields the [[Double descent]] curve. The same idea appears for kernels as the [[Gaussian design ansatz]], and the source says that the Gaussian formulation is what Gaussian min-max theorems and the replica method can be applied to ([[hu2022universality]], Section I-B). What it does not do is the subject of [[Limitations of the kernel regime]]: the features do not adapt, and a network that learns them is outside the equivalence.
