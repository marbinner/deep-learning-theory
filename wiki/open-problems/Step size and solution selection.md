---
type: open-problem
summary: "When do two stable step sizes lead gradient descent from the same initial weights to different limiting predictors?"
home: "[[Open problems]]"
prerequisites: ["[[Implicit bias of gradient descent]]"]
status: open
review: draft
---

> [!open]
> For which training problems — which losses, parameterizations and initializations — do there exist two step sizes, both small enough that the iterates converge to a global minimum of the training loss, such that gradient descent from the same initial weights reaches two different limiting predictors?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own. What is missing for a precise statement is a class of problems that the question is asked over: the answers below split the problems by the loss, and a complete answer would say for every problem of a named class whether the limit depends on the step size. The question is the step-size half of the question [[Optimizer-dependent implicit bias]] asks about the optimizer as a whole, and it is the one the hub phrases as: when do two stable step sizes lead gradient descent from the same initial weights to different limiting predictors?

The word *stable* needs saying. A step size that diverges selects nothing, so the question is about step sizes on which the iterates converge to a global minimum of the training loss. Within those, two readings are possible, and the sources separate them. The first asks whether the limit is the same for *every* pair of stable step sizes; the second asks whether *some* pair of stable step sizes gives different limits. On the problems below the two readings come apart: steepest descent in the $\ell_{4/3}$ norm fails the first reading at every step size and the second at some pair, while gradient descent on a least squares problem satisfies the first for every step size in its stable range. A complete answer names, for each problem, which reading holds and where the boundary of the stable range lies.

## What is known

The answer for gradient descent itself is negative, and it is a theorem. In the underdetermined case with more parameters than samples and realizable data, and a loss that has a unique finite root — the squared loss, the Huber loss, the truncated squared loss — the gradients of the training loss lie in the span of the data for every weight, so the iterates stay in one affine manifold, which meets the set of global minima in a single point; if the iterates converge to a global minimum, the limit is the interpolator closest to the initialization, whatever the step size:

![[On a loss with a unique finite root, gradient descent converges to the closest interpolator whatever the step size]]

The same argument covers instance-wise stochastic gradients, and, from zero initialization, the generic momentum and acceleration updates of the source; so for this family the limit of gradient descent depends only on the initialization, whatever the step size, the momentum or the mini-batch size. The characterization extends to mirror descent, whatever the step sizes, provided the iterates converge to a global minimum:

![[Mirror descent converges to the minimum Bregman divergence interpolator]]

Gradient descent is the case of the Euclidean potential, and the closest interpolator is the minimum-norm one; for least squares from zero initialization this is the classical minimum-norm solution:

![[Gradient descent from zero converges to the minimum-norm least squares solution]]

[[gunasekar2018characterizing]] asks for characterizations in terms of the optimization geometry and the initialization, independent of the step sizes, the momentum and the stochasticity, and its examples show where that characterization holds and where it does not. Three of them show it.

Steepest descent in a norm other than a quadratic one. For the exponential loss on separable data the limit direction is characterized for every norm and every bounded step size below an explicit bound:

![[Steepest descent in a norm converges to the maximum-margin separator of its ball]]

But for the squared loss, which does not drive the iterates to infinity, the question is which of the many global minima the iterates reach, and there the step size decides. In a two-point problem, steepest descent with respect to the $\ell_{4/3}$ norm converges to a global minimum that depends on the step size, and even in the limit $\eta \to 0$ the limit is not the interpolator of smallest $\ell_{4/3}$ norm:

![[Steepest descent in the forty-thirds norm selects a global minimum that depends on the step size]]

So the failure is not a large-step-size effect: it persists as the step size goes to zero. The paper reports it "even for $\ell_p$ norms where $\lVert \cdot \rVert_p^2$ is smooth and strongly convex", without stating that $\lVert \cdot \rVert_{4/3}^2$ has this property.

Adaptive methods. On separable data with the exponential loss, AdaGrad's accumulated preconditioner stays bounded, so the initialization, the initial preconditioner and the step size keep a non-vanishing contribution to the limit direction, for any fixed and bounded step size $\eta$ and any initialization of the weights $w_0$ and the preconditioner $G_0$ satisfying the conditions of Theorem 7:

![[AdaGrad on separable data has a limit direction that depends on the initialization and the step size]]

The same kind of dependence was seen in an experiment: Adam on separable data converges to a zero-training-error solution that is not the maximum-margin direction that gradient descent selects (soudry2018implicit, Figure 3):

![[Adam on separable data does not converge to the maximum-margin direction]]

Factorization. When the predictor is written as a product of factors, the step size and the initialization enter through the factorization, and what survives is weaker. For almost all data separable by a positive semidefinite classifier with the exponential loss, the limit direction of the factors is a first-order stationary point of the minimum-nuclear-norm margin problem, for any full-rank initialization and any finite step-size sequence — but only under the conditions that the updates and the gradients converge in direction:

![[Gradient descent on a monotone factorized problem reaches a first-order stationary point of the minimum-norm margin problem whatever the step size]]

The source itself notes that for the squared loss the bias towards the minimum nuclear norm is not exact at finite step sizes and finite initialization, since zero is a saddle point of the factorized objective.

Read together — this wiki's reading of the statements above — they bear on the question in both directions. For gradient descent on a loss with a unique finite root, no pair of stable step sizes gives different limits: the limit is the closest interpolator, whatever the step size. For steepest descent in a non-quadratic norm with the squared loss, and for AdaGrad, pairs of stable step sizes do give different limits, and in the steepest descent example the difference persists as the step size goes to zero. The factorized theorem is the exception in the other direction: it is robust to the step size and the initialization, so it does not show a dependence. What no statement above covers is the middle: a problem on which gradient descent itself, with its usual Euclidean geometry, has two stable step sizes that select different limits.

## What a solution would have to show

A solution would settle the question for a named class of problems, in one of two forms.

The negative form, which the wiki's own work below takes up: a training problem — a loss, a parameterization, an initialization — with two step sizes, each small enough that the iterates converge to a global minimum of the training loss, from the same initial weights, whose limits are different predictors. The problem must be one on which the positive results do not apply: not a loss with a unique finite root trained in its direct parameterization, where the closest-interpolator theorem holds, and not one of the examples above, which already show the dependence. The two limits must be proved different, not measured: the sources that show a dependence do so by trajectories at several step sizes, and a proof would have to give the two limits in closed form or bound their difference away from zero.

The positive form: a theorem that for a named class of problems every pair of stable step sizes gives the same limit, with the class stated in terms of the setup — the loss, the parameterization, the geometry of the update — and the boundary of the stable range characterized. [[On a loss with a unique finite root, gradient descent converges to the closest interpolator whatever the step size]] is one such theorem for direct parameterizations; a complete answer would say how far beyond it the conclusion holds, for instance to the factorized parameterizations of [[Gradient descent on a monotone factorized problem reaches a first-order stationary point of the minimum-norm margin problem whatever the step size]], whose convergence-in-direction conditions are the obstacle.

What the results above leave out of both forms, on this wiki's reading of them: among the statements above, none characterizes the set of stable step sizes of a problem — which step sizes converge to a global minimum at all — so "two stable step sizes" is at present read as "step sizes on which the iterates converge", a condition each example satisfies by construction. And none says what the step-size dependence does to generalization: the sources that show a dependence do not measure the test error of the limits they select.

## Approaches tried

The geometry approach. [[gunasekar2018characterizing]] asks which global minimum an algorithm reaches and characterizes it in terms of the geometry of the update — the potential of mirror descent, the norm of steepest descent, the preconditioner of AdaGrad — and asks for characterizations independent of the step size. Its characterizations hold for mirror descent and, for the exponential loss, for steepest descent in any norm; they fail for AdaGrad, for steepest descent in a non-quadratic norm with a loss with a unique finite root (Example 5, the squared loss), and for the factorized parameterization, whose convergence-in-direction conditions the source states and leaves to future work. The paper treats linear predictors and one output, and states that extending the characterizations to non-linear models, especially neural networks, is future work.

The margin approach. [[soudry2018implicit]] shows that on separable data with an exponential-tailed loss and a step size below an explicit bound the norm of the iterates diverges and only the direction matters, and characterizes the direction gradient descent reaches — the maximum-margin one — while observing that changing the optimizer changes the bias. On separable classification data the question is then about the direction, and on a loss with a unique finite root, where the iterates converge to a point, about the point. Its own characterization is for gradient descent; the bias of Adam is an experiment there, and its characterization was left open, which [[gunasekar2018characterizing]] then took up for AdaGrad.

The direct-computation approach. The wiki's own work below computes the limits of gradient descent on a small problem in closed form and compares them at two step sizes, without running either run to convergence. It is the method a negative answer to the question would take: exhibit the two limits and prove them different.

## Research on this topic

- [[Two stable step sizes select different predictors in a two-layer linear network]] — this wiki's own proposition, not peer reviewed: in a two-layer linear network with one hidden unit, on a single training example, the step sizes $1/10$ and $1/5$ both drive the training loss to zero from the same initialization, and the two runs reach provably different predictions on an unseen input, with the limiting difference of the squared factors bounded away from zero at both step sizes. It is an example, beyond the published theorems, of gradient descent on a factorized problem with two stable step sizes and different limits; the published factorized theorem (Theorem 8 of [[gunasekar2018characterizing]]) covers factorized linear predictors under convergence-in-direction conditions and does not treat two-layer networks.

## Evidence and limits

The positive answers are theorems of [[gunasekar2018characterizing]] and [[soudry2018implicit]] for linear predictors and, for the factorized problem, for one output; the paper states that extending them to non-linear networks is future work. The closest-interpolator theorem needs the data realizable and the loss to have a unique finite root, and its statement needs the iterates to converge to a global minimum, which the paper does not prove for every step-size sequence. The steepest descent example is an empirical observation on one two-point dataset at several step sizes, reported as a figure rather than a theorem; the source does not prove that the limit depends on the step size for every dataset, nor for which other norms. The AdaGrad theorem is for the exponential loss and separable data, and its conclusion is about the limit direction whenever it exists. The factorization theorem concludes only that the limit direction is a first-order stationary point of the margin problem, not that it is its global minimum, and it needs the updates and the gradients to converge in direction, which the source does not prove. The Adam observation is a single experiment on a small synthetic dataset. On this wiki's reading of the sources above, none says which of the selected solutions generalizes better.