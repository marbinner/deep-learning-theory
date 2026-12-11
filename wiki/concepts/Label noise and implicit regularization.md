---
type: concept
summary: Training with fresh noise on the labels adds gradient noise that biases training towards flatter minima, measured by an implicit regularizer in two theorems and on CIFAR-10.
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Flat minima]]", "[[Implicit regularization of SGD]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Adding fresh noise to the training labels at every step biases stochastic gradient descent towards flatter minima, and the bias can be written as a regularizer that grows with the curvature of the training loss.

**Label noise and implicit regularization** is the study of what training on noisy labels selects among the many parameter vectors that fit the training data. The noise here is not a property of the dataset that is fixed once: it is added to the labels of the batch at every step, so the gradient that the optimizer uses is a random variable even at a point where the clean gradient vanishes. The effect matters because training with noisy labels can improve generalization, and because it makes the label noise, the learning rate and the batch size into quantities that decide which solution training reaches ([[damian2021label]]; [[blanc2020implicit]]). The page states the procedure ([[Label-noise stochastic gradient descent]]), the two regularizers that the literature derives for it ([[Implicit regularizer of label-noise SGD]] and [[Sharpness-penalizing regularizer of label-noise SGD]]), a local theorem on which zero-error points training leaves ([[Label-noise SGD is repelled from zero-error points that do not minimize the implicit regularizer]]), a global theorem on where it converges ([[Label-noise SGD converges to a stationary point of a sharpness-penalized loss]]), and the measurement on CIFAR-10 ([[Label-noise SGD escapes poor zero-error minima on CIFAR-10]]).

## Intuition

At a step, the optimizer sees the loss on the batch with the labels perturbed. The update of [[label-noise stochastic gradient descent]] is the clean gradient step plus a term from the difference between the batch and the full sample plus a term from the label noise ([[damian2021label]], Eq. (3)). The label-noise term is the average, over the batch, of the noise on each label times the gradient of the model at that example. Its mean is zero, but its covariance is the average outer product of the model's gradients, scaled by the noise variance, the learning rate squared and the inverse batch size. The noise is therefore not the same in every direction: it is larger in directions in which the model's output changes quickly with the parameters.

Near a parameter vector that fits the training data, those directions are the directions of large curvature of the loss. The noise keeps pushing the parameters, and it pushes them more in the sharp directions. The clean gradient pulls them back towards the minimum, and it pulls harder where the curvature is larger. In the source's Ornstein–Uhlenbeck approximation, the two balance at a variance that does not depend on the curvature; what does depend on it is the time to reach that balance ([[blanc2020implicit]], Section 3.3). Training therefore need not stop at the first zero-error point it reaches: a zero-error point at which the implicit regularizer still has a gradient along the directions that preserve the fit repels it, and as it moves away it lowers the regularizer; a point at which that gradient vanishes keeps it near ([[blanc2020implicit]], Theorem 1). The two theorems below turn this picture into statements, one about a zero-error point and one about the whole trajectory. The first is local and the second is global, and neither is a proof for an arbitrarily long run of a deep network at a fixed learning rate.

## The smallest model that shows it

> [!notation]
> - $a$ — the curvature of a quadratic bowl; $a_1$ is the sharper and $a_2$ the flatter.
> - $c$ — the curvature of a bowl in the regularizer formula, $a_1$ or $a_2$.

Take a loss that is one of two quadratic bowls, both with zero loss and the same value at the bottom:

$$\mathcal{L}(\theta) = \frac{a_1}{2}(\theta-\theta_1)^2 \quad \text{near the first}, \qquad \mathcal{L}(\theta) = \frac{a_2}{2}(\theta-\theta_2)^2 \quad \text{near the second},$$

with $a_1 > a_2 > 0$. The Hessian is $a_1$ in the first and $a_2$ in the second, so the first is the sharper minimum. The [[sharpness-penalizing regularizer of label-noise SGD]] at the bottom of a bowl of curvature $c$ is

$$-\frac{1}{2\eta}\log\left(1-\frac{\eta c}{2}\right),$$

which increases with $c$ on the range $0 < \eta c < 2$ that the learning-rate condition allows. The flatter bowl therefore has the smaller regularizer, and the regularized loss $\mathcal{L} + (\eta\sigma^2/B)\mathcal{R}$ is smaller at the flatter of two zero-loss minima. The strength of the preference is the factor $\eta\sigma^2/B$: it grows with the learning rate and the noise variance and falls with the batch size.

The other regularizer is the trace of the average outer product of the model gradients over the training inputs. At a zero-error point of the squared loss, that average is the Gauss–Newton part of the Hessian, so for the two quadratic bowls it is smaller at the flatter point. Both regularizers are read at a point that fits the data; neither says that training reaches the bottom of either bowl.

## Formal statement

The procedure is stochastic gradient descent with a fresh perturbation of the labels at every step:

![[Label-noise stochastic gradient descent]]

[[blanc2020implicit]] measures the bias by the average squared norm of the model's parameter gradient at the training inputs:

![[Implicit regularizer of label-noise SGD]]

[[damian2021label]] measures it by a function of the Hessian of the training loss, which is the quantity that its global theorem controls:

![[Sharpness-penalizing regularizer of label-noise SGD]]

The local statement is about a zero-error point. It gives a condition under which training stays near such a point, and the condition under which it leaves and lowers the regularizer:

![[Label-noise SGD is repelled from zero-error points that do not minimize the implicit regularizer]]

The global statement replaces the local condition with a trajectory that follows gradient descent on the regularized loss. It says that the iterates reach an approximate stationary point of the training loss plus the sharpness-penalizing regularizer, with a strength that is the learning rate times the noise variance over the batch size:

![[Label-noise SGD converges to a stationary point of a sharpness-penalized loss]]

The two statements are at different scales. The local one describes a time window of order the learning rate to the power $-1.6$ around a zero-error point, and it says which points repel the dynamics. The global one describes a number of steps polynomial in the reciprocal of its accuracy, and it says that the trajectory follows a regularized loss rather than only the training loss. The global one assumes a smooth model, a learning rate below the stability threshold and a start near a global minimizer; the local one assumes a smooth model, a small constant learning rate and a zero-error point. Neither states a rate for a deep network at a fixed learning rate outside those conditions.

## Evidence and limits

The empirical case is a ResNet18 on CIFAR-10, started at two zero-training-error solutions that generalize poorly. [[damian2021label]] reports that label-noise SGD leaves both, lowers the trace of the Hessian and reaches test accuracy at or near the minibatch-SGD baseline:

![[Label-noise SGD escapes poor zero-error minima on CIFAR-10]]

[[damian2021label]] reports the measurement as supporting the theorem: the trace of the Hessian, which the paper uses as a lower bound on its regularizer, is strongly correlated with test accuracy over training ([[damian2021label]], Section 4). It does not show that the endpoint is a global minimum of the regularized loss, and it is one architecture on one dataset.

Two limits belong to the theory. The local theorem is about a neighborhood of a point that already fits the data, and it does not prove that training reaches a minimizer of the implicit regularizer; the global theorem assumes a start near a global minimizer, so it does not say how training finds one. The global theorem also assumes a smooth model, which excludes an unsmoothed rectified linear activation, and its notion of an approximate stationary point is weaker than first-order stationarity of the rescaled loss. Damian et al. include the minibatch noise in the analysis and argue that the label noise dominates it in their regime; the local theorem of Blanc et al. analyzes one example at a step, with no minibatch noise ([[damian2021label]], Section 3.1; [[blanc2020implicit]], Section 3).

The effect is also not the same as the effect of the batch size alone. [[Implicit regularization of SGD]] derives a bias from the noise of the minibatch gradient, with strength set by the learning rate over the batch size; here the noise is added to the labels, its covariance is the Gauss–Newton matrix, and its strength is set by the learning rate times the noise variance over the batch size. The experiments of the global theorem use label noise on top of minibatches ([[damian2021label]], Section 4).

## Relation to other ideas

- [[Implicit bias]] is the general property: an algorithm selects one of the parameter vectors that minimize the objective. This page is the case in which the selection comes from noise added to the labels.
- [[Implicit regularization of SGD]] is the selection from the noise of the minibatch gradient. Its noise covariance is the covariance of the per-example gradient; the label-noise covariance is the average outer product of the model gradient, which at a zero-loss point is the Gauss–Newton part of the Hessian ([[damian2021label]], Eq. (3)).
- [[SGD noise]] is the structure of the minibatch noise, its scale and its dependence on the loss. The label-noise term is a second source with a different covariance.
- [[Flat minima]] is the hypothesis that flatter minima generalize better. The statements here say that label-noise SGD prefers flatter minima in their settings; they do not by themselves establish that the flatter endpoint generalizes better, which the CIFAR-10 finding reports for one setup.
- [[Edge of stability]] is the regime at or above the stability threshold $2/\lambda_{\max}(H)$ that the global theorem excludes. The sharpness-penalizing regularizer grows without bound as the learning rate approaches that threshold, which [[damian2021label]] discusses in Section 6.1 without analyzing that regime.
- [[Sharpness-aware minimization]] is an algorithm that minimizes the loss in a neighbourhood of the parameters, an explicit penalty on the largest Hessian eigenvalue. [[damian2021label]] compares its penalty with the large-learning-rate limit of the sharpness-penalizing regularizer, where both approach the spectral norm of the Hessian (Section 6.1).

The open part is the step from these settings to a deep network trained for a long time at a fixed learning rate. The local theorem is limited to a neighborhood and a short window, the global theorem assumes a smooth model and a start near a global minimizer, and the empirical finding is one architecture and one dataset. What happens at the edge of stability, and whether the regularized endpoint is the one that generalizes, are not settled by the statements on this page.