---
type: concept
summary: On separable data with a loss that has an exponential tail, gradient descent drives the weight vector to infinity while its direction approaches the maximum-margin classifier, slowly.
home: "[[Generalization]]"
prerequisites: ["[[Implicit bias of gradient descent]]", "[[Gradient descent]]"]
status: partial
review: draft
---

> [!claim]
> On data that a linear predictor can separate, gradient descent on a loss with an exponential tail makes the weight vector grow without bound, and the direction of the weight vector converges to the maximum-margin classifier; the convergence is only logarithmic in the number of steps.

A linear predictor that fits separable data has no finite minimizer of the logistic loss: the loss falls to zero only as the weight vector grows without bound. The norm therefore cannot be the quantity that the algorithm selects. The direction can be, because it alone decides the classifier, and the direction does converge, to the solution of the hard-margin support vector machine. Soudry et al. prove this for gradient descent on any smooth decreasing loss with an exponential tail, from any initialization and with any small enough step size [[soudry2018implicit]]. The result is one of the clearest cases of [[implicit bias]]: neither the norm nor the margin constraint appears in the objective, yet the path of the algorithm singles out the maximum-margin direction. The same direction survives stochastic gradients, and the page ends with what happens when the data is not separable and when the tail of the loss is heavier.

```widget
id: gradient-descent-maximum-margin
caption: Ten points in the plane that a line through the origin separates, the separator of the [[maximum-margin classifier]] in grey with the edges of its margin, and the separator that gradient descent on the logistic loss has reached after a chosen number of steps. [[Gradient descent on separable data converges to the maximum-margin direction]] says that the two directions agree in the limit; the approach is slow because the weight vector grows only like the logarithm of the number of steps. The grey separator is computed exactly and the coloured one is a simulation.
```

## Intuition

Write the training loss on a linear predictor as a sum of terms, one for each example, each a decreasing function of the margin of that example. Gradient descent adds a multiple of the negative gradient at every step, and the negative gradient is a sum of the input vectors, each weighted by how fast the loss still falls on that example. As the weight vector grows, every margin grows, so every weight falls. The weights that fall slowest are those of the examples with the smallest margin, the ones nearest the separating hyperplane. In the limit the negative gradient is therefore a non-negative combination of those examples alone. Soudry et al. give this argument in their proof sketch [[soudry2018implicit]].

That is exactly the form of the Karush–Kuhn–Tucker conditions of the hard-margin problem: the maximum-margin weight vector is a non-negative combination of the examples that touch its margin, and the examples that do not touch it have zero weight. The normalized iterates approach a vector with those conditions, so they approach the maximum-margin direction. Soudry et al. make the argument precise by showing that the component of the iterates along the maximum-margin vector grows like $\log t$ while the component across it grows at most like $\log\log t$, and stays bounded for almost every dataset [[soudry2018implicit]].

Two features of the problem make the limit independent of the details. First, the objective is invariant to the scale of the weight vector in the limit: multiplying $w$ by a positive constant does not change the predicted classes, and as the loss falls only the direction matters. Second, the effect of the initialization is a fixed vector added to the iterates, and a fixed vector is negligible against a component that grows like $\log t$. This is why the result holds from any starting point [[soudry2018implicit]], unlike the least-squares case, where the limit depends on the initialization [[Minimum-norm interpolation]].

## The smallest model that shows it

Take two points in the plane, $x_1 = (1, 0)$ and $x_2 = (0, 2)$, both with label $1$. A linear predictor $w^\top x$ classifies both correctly when $w_1 > 0$ and $w_2 > 0$. The [[maximum-margin classifier]] is the weight vector of smallest norm that gives both a margin of at least one:

$$\hat w = \arg\min_w \lVert w \rVert^2 \quad \text{such that} \quad w_1 \ge 1 \text{ and } 2 w_2 \ge 1 .$$

Both constraints are tight at the optimum, so $\hat w = (1, 1/2)$ and $\lVert \hat w \rVert = \sqrt{5}/2$. The ratio of the two coordinates is $2$, and it is this ratio, not the norm, that decides the classifier. Nacson et al. use the same two points to show what a heavier tail does [[nacson2019convergence]].

Gradient descent on the logistic loss from $w_0 = 0$ does not jump to this vector. It moves in a direction that starts away from $\hat w$ and turns towards it, as the figure shows for a larger sample. The theorem below says that the iterates grow without bound, that the ratio of their coordinates tends to $2$, and that the angle to $\hat w$ falls to zero. The rate is the subject of the formal statement below. The same two points also show where the result stops: with a loss whose tail is a power law rather than an exponential, the ratio of the coordinates tends to $2^{1/3}$ instead, so the direction is not the maximum-margin one [[A power-law tail sends gradient flow away from the maximum-margin classifier]]. The tail of the loss, not only its monotonicity, decides the limit.

## Formal statement

The object that the iterates approach is the solution of the hard-margin problem.

![[Maximum-margin classifier]]

The main theorem says that gradient descent on any smooth decreasing loss with an exponential tail reaches the direction of the maximum-margin classifier. The logistic and exponential losses both have such a tail.

![[Gradient descent on separable data converges to the maximum-margin direction]]

The theorem is about the limit of infinite training time. At any finite time the direction is not yet the maximum-margin one, and the theorem says how far it is: the distance falls like $1/\log t$ for almost every dataset, and the training loss falls like $1/t$. The two rates are far apart, so a loss that looks negligible can still leave the direction far from its limit.

Stochastic gradients do not change the limit. Nacson et al. prove that stochastic gradient descent with a fixed learning rate, on minibatches drawn with or without replacement, produces the same logarithmic growth of the weight vector along the same maximum-margin direction, and that with sampling with replacement, when the support vectors span the data, the batch size changes only the constants when the learning rate is kept proportional to it [[nacson2019stochastic]].

![[Stochastic gradient descent on separable data converges to the maximum-margin direction]]

Mirror geometry replaces the Euclidean norm with the norm of a mirror potential, and the direction the algorithm reaches is the maximum-margin direction of that geometry. Yang et al. prove this for normalized momentum mirror flow and descent: the flow is globally defined, and both algorithms converge in direction to the maximum-margin direction of the mirror norm, with rates the homogeneity degree of the potential and the step-size schedule set. The momentum does not change the selected direction, or the rates: it changes the trajectory and the constants alone.

![[Normalized momentum mirror flow converges to the maximum-margin direction of the mirror geometry]]

![[Normalized momentum mirror descent selects the same maximum-margin direction as momentum-free descent]]

Separability is not needed for a maximum-margin direction to appear. When the data is not separable, the logistic risk can have a finite minimizer, but the data still determines a maximal linearly separable subset, and the direction of the iterates is the maximum-margin predictor of that subset. Ji and Telgarsky prove this for gradient descent on the logistic loss, with a step size that decreases like the inverse square root of the step [[ji2019implicit]].

![[Gradient descent on non-separable data follows the maximum-margin direction of its separable part]]

The exponential tail is not a technical convenience. With a loss that decays like a power law, the same computation on the same two points gives a different direction, so the maximum-margin bias is not shared by every decreasing loss: the tail decides.

![[A power-law tail sends gradient flow away from the maximum-margin classifier]]

The bias carries over to in-context multiclass classification. On training tasks drawn from a [[Spectral in-context classification task|spectral generator]], gradient descent on the cross-entropy loss of a [[Linear attention model|linear self-attention layer]] converges in direction to the solution of a multiclass attention max-margin problem, under a realizability condition on the tasks and a matching condition on the multipliers of their max-margin problem.

![[Gradient descent on multiclass in-context classification converges in direction to the max-margin solution]]

## Evidence and limits

The evidence for the bias is a set of theorems about linear predictors, and the theorems are sharp in their rates. Soudry et al. show that these rates are tight, up to the $\log\log t$ factors: the loss falls as $O(1/t)$ while the direction approaches the limit only as $O(1/\log t)$ for almost every dataset, and as $O(\log\log t/\log t)$ in degenerate cases [[soudry2018implicit]]. The rate is not an artifact of the proof; it is the rate at which the component along the maximum-margin vector outgrows the component across it.

The slow rate has a practical consequence that the source draws out: the validation loss can increase like $\log t$ while the validation error slowly improves, because the growing norm makes the loss on the examples that are still misclassified grow, even as the classifier improves [[soudry2018implicit]]. A training curve that uses the loss to decide when to stop can therefore stop before the direction has settled. The theorem does not say that the maximum-margin direction generalizes best; it says which direction the algorithm reaches, and the two questions are separate.

The limits are the setting of the theorems. They concern a linear predictor, and the proofs use the fact that the predictor is linear in the parameters. Soudry et al. present an experiment with a convolutional network on CIFAR-10 as motivation for the same behaviour, and do not prove the theorem for a network [[soudry2018implicit]]. For a homogeneous network the analogous statement is about limit points of the normalized parameters and a margin-maximization problem in parameter space, which is [[Implicit bias of homogeneous networks]] and not a consequence of the linear theorem. The theorems are about gradient descent and stochastic gradient descent, and say nothing about adaptive optimizers; [[Optimizer-dependent implicit bias]] treats the question of how another algorithm differs.

The mirror-geometry theorems are proved for the smoothed potential, which the source transfers to the base potential with an error of the order of the smoothing parameter, and their network results are experiments, not theorems: the linear predictor is the setting the theorems cover [[yang2026implicit]].

The non-separable result has its own limit. It identifies the direction as the maximum-margin predictor of the maximal linearly separable subset, which the source constructs by a greedy procedure, and it proves the rate for a particular decreasing step-size schedule. It does not say that the direction is a good classifier on new data [[ji2019implicit]].

## Relation to other ideas

The maximum-margin bias is the classification case of [[Implicit bias of gradient descent]], which treats the least-squares case, this case, matrix factorization and homogeneous networks as one question: which solution does the algorithm select among many? The least-squares analogue is [[Minimum-norm interpolation]], where the selected solution has the smallest Euclidean norm and the initialization must be zero. Here the norm diverges and the initialization does not matter, which is the sharpest difference between the two cases.

The margin that the algorithm selects is the same quantity that appears in [[Margin theory]], where a large margin is a route to a generalization bound. The theorem connects the two only through the direction: it says that gradient descent reaches the maximum-margin classifier, not that the maximum-margin classifier has a small test error. The gap between the selected solution and a good solution is the subject of the rest of the [[Generalization]] hub.

The result extends in two directions that the wiki treats apart. Homogeneous networks replace the norm of the weight vector by the norm of the parameters to the power of the homogeneity order, and the limit is a Karush–Kuhn–Tucker point of a margin problem rather than the global maximum-margin solution; that is [[Implicit bias of homogeneous networks]]. Other algorithms replace the Euclidean norm by another norm, or by an adaptive metric, and select a different direction; that is [[Optimizer-dependent implicit bias]]. The linear theorem on this page is the case in which both the model and the algorithm are simple enough that the selected direction is known exactly.
