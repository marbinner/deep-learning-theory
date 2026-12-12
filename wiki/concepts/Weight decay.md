---
type: concept
summary: A shrink of the weights at every step; it is a quadratic penalty for plain gradient descent, not one for adaptive methods, and in normalized networks it acts on the effective learning rate.
home: "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent]]", "[[Normalization layers]]"]
status: partial
review: draft
---

> [!claim]
> Weight decay multiplies the weights by a factor just below one at every step. For stochastic gradient descent at a fixed learning rate that is exactly a quadratic penalty on the weights; for an optimizer that rescales the gradient coordinate by coordinate it is not; and in a network whose output does not change when a layer's weights are rescaled, the penalty cannot constrain the function at all, and what the decay does is raise the effective learning rate.

**Weight decay** is one of the standard regularizers of the training toolbox: at every step the parameters are multiplied by a factor slightly less than one, so that they are pulled toward the origin at a rate that does not depend on the gradient ([[zhang2019three]], Section 1). It is usually described as a penalty on the size of the weights, and for the plainest optimizer that description is exact: [[Weight decay and L2 regularization coincide for stochastic gradient descent]] proves that the update is the same as the one that a quadratic penalty of the same strength produces. The identification breaks in two places. An optimizer that rescales the gradient coordinate by coordinate applies the penalty's gradient with the same per-coordinate factors as the loss gradient, so the penalty is no longer the same rule ([[Weight decay and L2 regularization differ for preconditioned optimizers]]). And a network with a normalization layer computes the same function at every scale of its weights, so a penalty on their norm cannot make the function simpler: the decay changes the scale, and the scale sets the effective learning rate of the layer ([[Weight decay raises the effective learning rate of a scale-invariant layer]]). In the experiments of [[zhang2019three]] on batch-normalized image classifiers trained with SGD or Adam, that change of the effective learning rate accounts for most of the generalization benefit that weight decay gives; with K-FAC the source finds that the effective-learning-rate mechanism does not apply and that the decay on the batch-normalized layers gains through the smaller effective damping instead.

## Intuition

Take the penalty at its word first. A gradient step on the objective with a quadratic penalty carries a pull towards the origin whose strength is the decay coefficient times the distance from it; at an optimum the pull balances the gradient of the loss. That is the picture that makes weight decay a regularizer, and [[zhang2019three]] (Section 1) states it as an interpretation rather than a result: weight decay is widely interpreted as a form of L2 regularization because it can be derived from the gradient of the L2 norm of the weights in the gradient descent setting, and the paper lists findings that cast doubt on that interpretation. Where the function does change with the norm of the parameters, the pull is real; the rest of this page is about where it is not.

The first place where it fails is the optimizer. An adaptive method divides the step in each coordinate by a running measure of the size of the gradient in that coordinate. If the penalty is part of the loss, its gradient is divided by the same measure, so a coordinate whose gradient is usually large is penalized less than a coordinate whose gradient is usually small, and the balance that the penalty strikes is not the balance between the loss and the norm of the parameters. Decoupled weight decay applies the shrink to the parameters directly, after the adaptive step, and every coordinate is shrunk by the same factor. Both the equality for plain descent and the difference for the rescaled one are exact statements about the iterates; the rest is measured, not proved.

The second place is the architecture. A normalization layer standardizes its input and then rescales and shifts it with learned parameters, so that multiplying the weight matrix of the layer by a constant leaves its output unchanged ([[Output invariant to a scaling of the weights]]). The function the network computes is then the same at every scale, and a penalty on the scale cannot prefer one function to another: by choosing a small scale one can make the penalty arbitrarily small without changing a prediction ([[zhang2019three]], Section 4.1). What is left is the effect on the trajectory. The direction of the weights is updated by the gradient projected across the sphere of constant norm, at a rate that is the learning rate divided by the squared norm ([[zhang2019three]], Equation 9), so weight decay, by keeping the norm small, keeps that rate large ([[vanlaarhoven2017l2]], Section 3.1).

## The smallest model that shows it

The smallest setting in which the two effects are visible separately is one normalized unit. Let the input be $x \in \mathbb{R}^2$, the weight vector $v \in \mathbb{R}^2$, and let the unit compute $\varphi\bigl(\langle v, x\rangle / \lVert v\rVert\bigr)$ for an activation $\varphi$, so that its output depends on the direction of $v$ and not on its norm. Let $\mathcal{L}(v)$ be the loss of the network that the unit feeds, as a function of $v$ alone. The invariance says that the loss is the same at every scale,

$$\mathcal{L}(\alpha v) = \mathcal{L}(v) \quad\text{for every } \alpha > 0 .$$

Two consequences follow, and they are the two halves of the page. First, the penalized objective $\mathcal{L}(v) + \frac{\lambda}{2}\lVert v\rVert^2$ has the same value of $\mathcal{L}$ at every radius, so moving $v$ along the radius changes only the penalty: the penalty has no effect on the function at an optimum, because the weights can be scaled to compensate ([[vanlaarhoven2017l2]], Section 2). Second, the update of the direction is the gradient projected across the sphere of constant norm, at the learning rate divided by the squared norm ([[zhang2019three]], Equation 9), which is the identity that [[Weight decay raises the effective learning rate of a scale-invariant layer]] states for a step. Halve the norm and the same gradient moves the direction four times as far. [[vanlaarhoven2017l2]] computes the norm at which the shrink from the decay balances the growth from the gradient noise, and finds it of order the learning rate over the decay coefficient to the power one quarter, so that the effective learning rate is of order the square root of that ratio (Section 4).

The same exercise without a normalization layer shows what the penalty is for. For a linear predictor with no normalization, as in the [[Ridge estimator]], the loss does depend on the norm of the weight vector, so the penalty changes the function that is fitted and not only the scale at which it is represented.

## Formal statement

The definition states the update, the next states the penalty it is usually identified with, and the three results say when the two are the same rule and when they are not.

![[Weight decay (definition)]]

The penalty it is compared with is a quadratic term in the objective, and its gradient is the pull that a plain descent step applies.

![[L2 regularization (definition)]]

The equality holds for stochastic gradient descent, whose step on the loss is the gradient itself, and it holds for the iterates, whatever the losses and the data.

![[Weight decay and L2 regularization coincide for stochastic gradient descent]]

The equality fails as soon as the optimizer applies a matrix to the gradient that is not a multiple of the identity, which is what an adaptive method does.

![[Weight decay and L2 regularization differ for preconditioned optimizers]]

In a network whose function is unchanged by a scaling of the weights, the penalty cannot count as a constraint on the function, and the decay is a change of the effective learning rate instead.

![[Weight decay raises the effective learning rate of a scale-invariant layer]]

## Evidence and limits

The identity for normalized networks is what the experiments test. The finding of [[zhang2019three]] is that in batch-normalized convolutional networks trained on image classification, most of the generalization benefit of weight decay is reproduced by matching the effective learning rate and not by any constraint on the function.

![[Weight decay in a batch-normalized network acts through the effective learning rate]]

The same paper separates two further mechanisms that have nothing to do with the effective learning rate ([[zhang2019three]], Sections 4.2 and 4.3). With K-FAC, a second-order method, the decay on a linear network with whitened inputs is a penalty on the Gauss-Newton norm, which is proportional to the squared Frobenius norm of the input-output Jacobian, the penalty of [[Jacobian regularization]]; the paper measures that K-FAC with weight decay reduces the Jacobian norm far more than SGD with weight decay does, and that the measured Jacobian norm correlates with the generalization gap. And because practical implementations of K-FAC damp their curvature matrix by a multiple of the identity, a large weight norm makes the damping dominate and turns the method into a first-order one; weight decay keeps the norm, and with it the damping, small. Both are measured on the paper's image-classification experiments, and the second is derived for the damped update.

What the page does not have is a theorem about test error. Every statement above is about the iterates of an update or about a measured accuracy; none of them says that a smaller norm, or a larger effective learning rate, gives a lower risk on data that were not seen. The experiments of [[zhang2019three]] are on image classification with VGG16 and ResNet32 on CIFAR-10 and CIFAR-100, with ResNet32 on CIFAR-100 alone for the effective-learning-rate mechanism, and with fully connected networks on MNIST and VGG11 to VGG19 on CIFAR-10 for the Jacobian experiments, with SGD, Adam and K-FAC; the source says that more analysis is needed to know how broadly its three mechanisms apply. The comparison of decoupled decay with a penalty for adaptive methods is measured on image classification as well, and [[loshchilov2019decoupled]] writes that its results must be verified on a wider range of tasks. Nothing on this page is a statement about transformers or language models.

Two further limits are worth stating because they are easy to misread. The equality for stochastic gradient descent is an equality of iterates at one learning rate. Written with a fixed decay factor per step, as the source writes it, it matches a penalty whose coefficient is that factor divided by the learning rate, so a schedule of the learning rate changes the penalty that the decay corresponds to; the source of the equality notes that the best decay and the best penalty are coupled through the learning rate for that reason ([[loshchilov2019decoupled]], Section 2). And the effective learning rate is not a free parameter: the norm that the decay holds down is set by the balance with the gradient noise, so the effective learning rate that results depends on the learning rate, the decay coefficient and the noise together ([[vanlaarhoven2017l2]], Section 4).

## Relation to other ideas

**Decoupled decay.** The rule that applies the shrink outside the adaptive step is [[AdamW]], and the source that proposes it reports that Adam with decoupled decay generalizes better than Adam with an L2 penalty on image classification, by a 15 percent relative improvement in test error at its default learning rate, and that the best decay and the best learning rate become more independent hyperparameters ([[loshchilov2019decoupled]], Sections 4.1 to 4.4). That is a measured claim about one optimizer and one family of tasks.

**Normalization.** The invariance that makes the penalty ineffective is the subject of [[Normalization layers]]: a batch-normalized layer is unchanged when the weight vector of one unit is rescaled, and a layer-normalized one when the whole weight matrix is rescaled and the incoming weights are shifted. Where the norm of the weights is otherwise free, the decay is what keeps it small, and through it keeps the effective learning rate large.

**The limit of a vanishing decay.** A different question is what weight decay selects when it is made small but not zero. In the limit of a vanishing decay, gradient flow first follows the unregularized flow to a stationary manifold and then drifts along it, and its limit points lie where the squared norm is smallest on that manifold; if the slow flow converges to a strict local minimum of that problem, the endpoint approaches it.

![[Gradient flow with small weight decay converges to a minimum-norm stationary point]]

This is the reading of weight decay as a tie-breaker among the solutions that fit the data equally well, and it is about gradient flow and about the limit of a vanishing coefficient; it does not say that a larger decay would improve the test risk, and it does not involve the effective learning rate.

**Explicit penalties elsewhere.** In linear regression the quadratic penalty is studied on its own, in the [[Ridge estimator]], where it has a closed form; [[Effective ridge regularization]] describes a penalty that no one adds, produced by the geometry of overparameterized data. For stochastic gradient descent, weight decay is the same quadratic term in the objective; for an optimizer whose preconditioner is not a multiple of the identity it is not, and the statements above say both where it is that term and where a normalized network leaves the penalty nothing in the function to constrain.
