---
type: concept
summary: "Updating by the sign of the gradient, a simplified model of Adam."
home: "[[Optimization]]"
prerequisites: ["[[Gradient descent (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Sign descent moves every coordinate by the same step in the direction of the sign of its gradient: it converges on a smooth non-convex objective when each sign is more often right than wrong, and it is the sign half of Adam.

**Sign descent** replaces the gradient of a step by its sign, coordinate by coordinate: the step has length $\eta$ in every direction and its direction is the orthant in which the gradient points. The gradient's magnitude is thrown away, so the update is unchanged when the gradient is rescaled, and a distributed worker can send one bit per parameter instead of a floating-point number. The rule is old — [[bernstein2018signsgd]] trace it to Rprop and note that it inspired RMSprop and Adam — and its modern use is twofold: as a communication-efficient optimizer in its own right, and as the simplest model of the sign behaviour of [[Adam]]. [[balles2018dissecting]] rewrite Adam's update as the sign of a momentum estimate times a per-coordinate variance-adaptation factor, and their experiments find that, with the exception of their language-modelling problem, the sign aspect accounts for most of the difference between Adam and momentum SGD.

The page treats the single-worker algorithm first. The convergence result is for a smooth non-convex objective and needs only that the sign of each stochastic-gradient coordinate is correct with probability above one half; the local comparison is on a stochastic quadratic problem, where the expected improvement of a gradient step is given exactly and that of a sign step is lower-bounded. What the page does not have is a theorem about a deep network's objective: the evidence there is the experiments of the sources.

## Intuition

A gradient step has length proportional to the norm of the gradient, so it is long where the objective is steep and short where it is flat. A sign step has the same length everywhere. In a well-scaled problem this is a crude but robust choice: the size of the gradient no longer sets the size of the step, and a coordinate whose gradient is large cannot dominate the update. The same property makes the method blind to scale. If every gradient is multiplied by a positive constant, sign descent does not change at all, while gradient descent changes its effective step size.

The sign is a biased estimate of the gradient: its expectation is not the gradient, and the errors of different examples do not cancel as they do in an average. What saves the method is that a single sign need not be very informative. The source of the convergence result on this page states the condition as a success probability: each coordinate of the stochastic gradient has the sign of the true gradient with probability strictly above one half. When this holds, a wrong sign costs a step of length $\eta$ in the wrong direction, and the right signs gain more than the wrong ones lose. When it fails, the iteration can be trapped: the sign of the stochastic gradient may be $\pm(1, -1)$ at every point of a line, so every update is parallel to the line, and no step size takes the iterate off it.

The geometry is not the Euclidean one. Sign descent is steepest descent in the $\ell_\infty$ norm, as [[bernstein2018signsgd]] note, so it is efficient when the problem is aligned with the coordinate axes and inefficient when it is rotated. A quadratic whose Hessian is diagonal is the best case; a rotation of the same quadratic mixes the coordinates and shrinks the gain of a sign step. This is the content of the smallest model below.

A fixed step size also has a price: near a minimum the sign of the gradient still points across the minimum, so the iterate oscillates around it with amplitude set by the step size. The convergence theorem therefore needs step sizes that decrease, and with a constant step size it guarantees only a neighbourhood whose size is proportional to the step size. The source's bound is convergence to such a neighbourhood, and its experiments show oscillations in the low-success-probability regime (Figures 3 and 6 of the source).

## The smallest model that shows it

The smallest setting in which the direction of a sign step can be compared with that of a gradient step is a stochastic quadratic problem, where the stochastic gradient is Gaussian and every quantity below can be computed.

![[Stochastic quadratic problem (definition)]]

At a point $\theta$, compare two update directions $z$ by the expected decrease of the objective after the step $\eta z$ that is optimal locally. The decrease is $\frac{1}{2}(\nabla_\theta \mathcal{L}^\top \mathbb{E}[z])^2 / \mathbb{E}[z^\top Q z]$. The numerator is the projection of the expected direction on the gradient; the denominator is the curvature in that direction.

For a gradient step the numerator is the squared gradient norm and the noise enters the denominator through the trace of the noise covariance against $Q$, which is $\tau^2 \sum_i \omega_i^3$. The noise and the curvature spectrum therefore interact: a direction in which the curvature is large is also a direction in which the gradient noise is large, because the noise covariance is $\tau^2 Q Q$. For a sign step the numerator is a weighted gradient norm and the denominator is at most the sum of the absolute entries of $Q$. The noise enters only through the success probabilities of the signs. The price is a factor equal to the fraction of $Q$'s absolute mass that lies on its diagonal: one for a diagonal $Q$, at least $1/p$ in general and about $1.57/p$ for a random orientation of the eigenvectors.

![[On a stochastic quadratic problem the sign direction is favoured by a diagonally dominant curvature]]

The inequality says that sign descent is expected to do well on noisy, ill-conditioned problems whose Hessian is diagonally dominant, and poorly on a rotated version of the same problem. This is a statement about one step at one point, at the step size that is optimal there; it is not a statement about the loss at the end of training. The simulations of the source on 100-dimensional stochastic quadratic problems show the same ordering: on the well-conditioned problem gradient descent is far ahead in the noise-free case, and the difference evens out when noise is added; on the ill-conditioned problem the two are roughly equal for a random rotation, and sign descent is clearly ahead for an axis-aligned eigenbasis (Figure 2).

## Formal statement

The object of the page is the update rule, which the wiki states once and every result below assumes.

![[Sign descent (definition)]]

The convergence result needs three conditions on the objective and the gradient estimate: the objective is bounded below, it is smooth with a constant per coordinate, and each sign of the stochastic gradient is correct more often than not. The last condition is not comparable with bounded variance — neither implies the other (Lemma 4) — and it does not require the estimate to be unbiased; the source says that it covers a broader class of gradient noise.

![[Sign descent converges for smooth non-convex objectives with mostly correct signs]]

The rate has the same dependence on the number of steps as the rate of stochastic gradient descent, but the norm is the $\rho$-norm of [[Rho-norm (definition)]]: a weighted $\ell_1$ norm whose weight in coordinate $i$ is $2\rho_i - 1$. When the success probabilities are close to one half, those weights are small and the bound can be arbitrarily weak. The source says that this is to be expected, because the sign then carries almost no information about the gradient (Section 5.1). The constant-step-size part of the theorem is the oscillation described above in the language of rates: the bound does not fall below a level set by the step size.

The reason the page calls sign descent a model of Adam is the following rewriting, which separates the two things Adam does.

![[Adam is variance-adapted sign descent]]

The first factor is the sign of the momentum estimate, and the second is a number between zero and one that shortens the step where the second moment is large compared with the first. In a Gaussian model the factor that minimizes the expected distance to the sign of the true gradient is close to the factor Adam uses, which is what makes the reading approximate. The source's experiments find that, with the exception of its language-modelling problem, the sign aspect accounts for most of the difference between Adam and momentum SGD on three of its four problems (Section 6.2).

## Evidence and limits

The theory above is for an arbitrary differentiable objective; the evidence that the rule is useful in deep learning comes from training runs. [[bernstein2018signsgd]] train ResNet-20 on CIFAR-10 and ResNet-50 v2 on ImageNet, and report that Signum, the momentum version of sign descent, matches Adam and trails SGD with a well-tuned weight decay by about two per cent on ImageNet.

![[Momentum sign descent matches Adam on ImageNet and trails tuned SGD by about two points]]

The same source measures the quantity that its theory says decides between sign descent and gradient descent: the density of the gradient and of the gradient noise, the squared $\ell_1$ norm divided by $p$ times the squared $\ell_2$ norm, which is one for a fully dense vector and near zero for a sparse one. In a ResNet-20 run on CIFAR-10 it finds both to be dense and of the same order throughout training, which puts the run in regime (II) or (III) of its comparison, where signSGD may be as fast or faster, or where the bounds do not separate the two methods (Figure 1 and Section 3). The source does not measure the density of the curvature, which its comparison also depends on, and leaves that for future work.

The limits are as important as the evidence. The convergence theorem assumes a success probability above one half at every point the run visits, and that condition can fail on a concrete problem: [[safaryan2021stochastic]] give a two-dimensional least-squares objective and a stochastic gradient oracle that returns the gradient of one of the two terms, on which the sign of the stochastic gradient is $\pm(-1,1)$ everywhere on a line; sign descent started on that line stays on it for every step size, while the objective has a unique minimizer at the origin (Section 3.2). The noise of the example is bimodal, the kind of distribution for which a sign can be reliably uninformative. The source's own experiments on the Rosenbrock function show the same dependence: as the mini-batch shrinks and the success probabilities approach one half, the constant-step-size rate goes from convergence through oscillation to divergence (Figure 3).

The comparison on the quadratic problem is local, and the paper says that it is unclear how far its properties hold for real problems (Section 2.1). The ImageNet result is one architecture, one data set and one set of hyperparameters, and the source tuned only the step size and the weight decay for Signum (Section 5). The experiments of [[balles2018dissecting]] on four problems also find that the usefulness of the sign aspect is problem-dependent: the two sign-based methods are clearly better on the training loss of two problems, but plateau and are overtaken on CIFAR-10, and the non-sign-based methods are better on character-level language modelling (Section 6.2). The same paper finds that the sign aspect carries the adverse generalization effect that Adam shows on its CIFAR-100 problem, which variance adaptation alone does not (Section 6.2). Nothing on this page says that sign descent generalizes better or worse than gradient descent.

## Relation to other ideas

Sign descent is a step-size rule, so it sits beside the other ways of choosing a step. [[Gradient descent (definition)|Gradient descent]] uses the gradient itself; sign descent uses only its direction and gives every coordinate the same length, which is steepest descent in the $\ell_\infty$ norm. [[Gradient clipping]] also shortens a step, but it keeps the direction of the gradient and shortens only when the norm exceeds a threshold; sign descent shortens every coordinate to the same length at every step. [[Momentum]] changes the direction by averaging gradients over time, and sign descent applied to the average is Signum or m-SSD, the version compared with Adam above.

Its closest relative is [[Adam]]. Adam's update direction is the sign of a momentum estimate, and its per-coordinate magnitude is a variance-adaptation factor. The page on [[Adaptive gradient methods]] is where the family belongs; sign descent is the member with neither the momentum nor the variance adaptation, and the convergence condition on this page is a condition on the shared sign operation. The convergence theory of the full family is different, because the variance adaptation changes the effective step size; the page [[Convergence of adaptive methods]] treats that question.

The second use of the sign is communication. A sign is one bit per coordinate, so a worker can send the update instead of the gradient. [[bernstein2018signsgd]] analyse a parameter server that receives one sign from each worker and sends back the sign of the sum, which it calls majority vote; [[safaryan2021stochastic]] extend the single-worker convergence result to this parallel setting under the same success-probability condition (Theorem 7). The scaling invariance that makes sign descent robust to the size of a gradient is also what limits it in the distributed setting: multiplying one worker's loss by a positive constant does not change the signs it sends, so sign-only aggregation cannot in general see the weights of heterogeneous local objectives (Section 5.3.1 of [[safaryan2021stochastic]]).

What the sources do not give is a relation between the curvature of a network's objective, the axis alignment of its Hessian and the success probabilities; they measure these quantities only along particular runs. The page [[Why adaptive methods beat SGD on transformers]] asks the same question for the adaptive family, where the sign is only one of the mechanisms. Sign descent is the member of the family whose update has no other moving part than the sign.
