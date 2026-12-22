---
type: concept
summary: Homogeneous networks trained with logistic-type losses drive their parameters to infinite norm, with every limit point of the normalized parameters along a stationary point of a margin-maximization problem.
home: "[[Generalization]]"
prerequisites: ["[[Implicit bias of gradient descent]]", "[[Maximum-margin problem for homogeneous networks]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Training a homogeneous network without regularization drives its parameters to infinite norm, with every limit point of the normalized parameters along a stationary point of the maximum-margin problem, and the training loss falls at rates set by the order of homogeneity.

**Implicit bias of homogeneous networks** is the preference that gradient descent and gradient flow show, among the parameter values that fit the data, for those that maximize the margin of the [[maximum-margin problem for homogeneous networks]] when the network is homogeneous in its parameters. The source generalizes the linear results to any network whose output is homogeneous in its parameters, smooth or not. Soudry et al. proved that for a linear predictor trained with logistic loss on separable data, the direction of the weights converges to the maximum-margin direction, with the training loss falling at least as fast as $1/t$ and the weight norm growing like $\log t$ up to a residual of $O(\log\log t)$ (Soudry et al., Theorem 3 and the rates after it). Lyu & Li carry this to deep networks whose output is homogeneous of degree $L$ in the parameters: for gradient flow the smoothed normalized margin increases and the parameters go to infinite norm, every limit point of the normalized parameters is along a stationary point of the maximum-margin problem, and the loss falls at rates set by $L$ (Lyu & Li, Theorems 4.1 and 4.4). For gradient descent on a homogeneous network with a smooth training loss and a small constant learning rate, the smoothed normalized margin increases and the parameters again go to infinite norm (Lyu & Li, Theorem 4.2); if in addition the loss and the curvature satisfy their conditions, a point of the direction sequence is a stationary point of the maximum-margin problem (Theorem 4.4). This page is the network-level companion of [[Implicit bias of gradient descent]]: it shows what the same preference becomes once the predictor is no longer linear in its parameters.

## Intuition

Homogeneity makes the scale of the parameters a free direction. If the network is homogeneous of degree $L$, multiplying the parameters by a positive scalar multiplies the output by the $L$-th power of that scalar, so the direction of the parameter vector carries all the prediction and the norm carries only the scale. The loss wants a large scale: with a logistic-type loss the training loss keeps falling as the network becomes more confident, and nothing in the loss rewards a small norm. The norm therefore grows without bound while the direction is the only thing left that the loss still determines.

Why do the limit points of the normalized parameters maximize the margin? Lyu & Li explain this through a quantity they call the normalized margin (Lyu & Li, Lemma 5.1 and its proof sketch): the growth of a smoothed version of it, which replaces the smallest per-sample margin by a log-sum-exp of all the per-sample margins, splits into a radial part and a tangential part. The radial part is the growth of the norm, and the tangential part is the turning of the direction. The key lemma says that the tangential turning is controlled by the radial growth, so once the norm has grown, the direction can turn only slowly; the direction is pushed towards the configurations that make the smoothed normalized margin large, which are the stationary points of the maximum-margin problem. The raw normalized margin need not increase at every step: the paper gives examples in which $\bar\gamma$ rises and falls over a short time interval, while some smoothed version of it is non-decreasing after the separation time (Lyu & Li, the discussion before Theorem 4.1). For gradient flow the proof decomposes the dynamics into the radial and tangential parts (Lemma 5.1): the radial growth is paid for by the growth of the smoothed margin, and the tangential part is small at arbitrarily late times, which makes those points approximate KKT points of the maximum-margin problem; every limit point of the normalized parameters is then a KKT point. The gradient descent proof follows the same argument with a smoothed margin built to cancel the discretization error a finite step makes (Lyu & Li, Appendix E).

Training drives the loss to zero and the norm to infinity along a path in direction space, and the question of the implicit bias becomes the question of which directions the normalized parameters approach. The loss and the norm are two sides of the same motion. A small loss means a large margin on every sample, and the margin grows with the norm of the parameters; so the loss falling forces the norm to grow, and the growth of the norm in turn pins the direction down. The rates of the loss and of the norm are both proved from the monotonicity of the smoothed normalized margin (Lyu & Li, the paragraph before Theorem 4.3).

## The smallest model that shows it

The result is stated for any deep network with an output that is homogeneous of degree $L$, with no restriction to one trainable layer or to a small network: the paper's examples are deep fully connected networks and deep convolutional networks with ReLU or LeakyReLU activations, and separately multi-homogeneous convolutional networks without bias terms. The source gives no smallest example; the result is stated for any network whose output is homogeneous of degree $L$, and the linear case is $L=1$.

## Formal statement

The setting is a network whose output is homogeneous of degree $L$ in its parameters, trained on a training set with a logistic-type loss. For gradient flow under assumptions (A1)–(A4) the smoothed normalized margin increases and the parameters go to infinite norm; for gradient descent on a homogeneous network with a smooth training loss and a small constant learning rate the smoothed normalized margin increases and the parameters again go to infinite norm. Under the additional conditions that the loss and the curvature satisfy, a point of the direction sequence is a stationary point of the maximum-margin problem. The training loss and the parameter norm then follow rates set by $L$.

![[Smoothed normalized margin]]

The two monotonicity results are the engine of the whole page:

![[Gradient flow increases the smoothed normalized margin on a homogeneous network]]

![[Gradient descent increases a smoothed normalized margin on a homogeneous network]]

The limit statement says that the normalized parameters approach, along a subsequence, a direction that is a stationary point of the maximum-margin problem. For gradient flow every limit point of the normalized parameters is along such a point; for gradient descent the source proves the same for every limit point of the sequence, and the direction itself need not converge (Lyu & Li, Appendix J):

![[Gradient flow on homogeneous networks converges to a KKT point of the maximum-margin problem]]

![[Gradient descent on homogeneous networks converges to a KKT point of the maximum-margin problem]]

The rates of the loss and the norm are stated with $\Theta$ in the source, so each bound holds up to constant factors in both directions:

![[The training loss and the parameter norm of a homogeneous network follow tight rates]]

For a tangent-kernel support vector machine, the KKT point is its maximum-margin direction, and the limit statement becomes a characterization of the directions the normalized parameters approach:

![[The limit point of homogeneous network training is the maximum-margin direction of a tangent-kernel support vector machine]]

The theorems above are about gradient flow and gradient descent, and their margin is measured in the Euclidean norm. Steepest descent in another norm leads to the same problem with that norm in place of the Euclidean one, [[Maximum-margin problem for homogeneous networks in a general norm|the maximum-margin problem in a general norm]]. For infinitesimal steps this holds for every limit point, for ReLU networks too:

![[Limit directions of normalized steepest descent flow on homogeneous networks are KKT points of the margin problem in its norm]]

[[Muon]] and [[Adam]] are not steepest descent, because their steps are computed from averages of past gradients. They come close to it if the learning rate vanishes and the direction of the parameters converges to one with a positive margin. That direction is then along a stationary point of the problem in the largest spectral norm of a layer for Muon, and in the $\ell_\infty$ norm for Adam without a stability constant ([[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]]; [[A converging run of Adam without a stability constant points to a KKT point of the infinity-norm margin problem]]). [[Optimizer-dependent implicit bias]] shows both theorems.

## Evidence and limits

The evidence is the theorems of Lyu & Li and, for the linear case they build on, of Soudry et al. The rates are stated as $\Theta$ bounds: the loss and the norm match the stated rate up to a constant multiple, and the paper calls them tight. They are not claimed to be unimprovable; no lower-bound construction is given for them, so a faster rate cannot be excluded by the statement. The limit point is a stationary point of the maximum-margin problem, not necessarily the unique maximum-margin point, and the source notes that without further assumptions one can construct examples in which the normalized margin is not globally optimal. The linear case proves more: for almost all data sets the residual of the direction is bounded, and the loss falls at least as fast as $1/t$ and the direction converges at rate $1/\log t$ (Soudry et al., Theorem 3 and the rates after it). The deep-network case does not claim this. The source also reports experiments on MNIST and CIFAR-10 in which the smoothed normalized margin keeps increasing after the model is fitted, on convolutional networks with and without biases; for the networks with biases the layer norms leave the bias terms out, except in the first layer (Lyu & Li, Appendix K). Soudry et al. report an experiment for a convolutional network on CIFAR-10 in which the training loss decays roughly like $t^{-1}$ and the norm of the last weight layer grows logarithmically [[soudry2018implicit]].

The assumptions matter at each step. The theorems assume homogeneity, which the source notes holds for ReLU and LeakyReLU networks once the bias terms are removed; and the smoothness condition (S1) of the gradient descent statement fails for ReLU networks, while the gradient flow statement holds for them under the weaker condition (A1) (Lyu & Li, the discussion of (A1) and (S1)). For gradient descent the smoothed normalized margin increases only when the training loss is smooth and the network output is twice continuously differentiable; the source notes that in the non-smooth case no inequality lower-bounding the loss decrement by the gradient norm is known. The limit statement needs the loss and the curvature conditions that pick out a stationary point, and even then only a point of the direction sequence need be one for gradient descent. The paper also shows that the direction itself need not converge: an example in its Appendix J has the direction turn without settling while the parameters still go to infinite norm (Lyu & Li, Appendix J).

![[Homogeneous network training conditions]]

![[Training loss below the separation threshold]]

For the optimizers with momentum more is assumed and less is proved [[gronich2026implicit]]. The convergence of the direction is an assumption, and the paper names a proof of it as an open question. The network has to be continuously differentiable, which leaves out ReLU. The paper can drop this if the normalized gradients of the outputs converge as well, and reports that they appear not to in its own ReLU runs. No rate is given, for the loss or for the direction, so these theorems say nothing about a run of finite length. In the paper's experiments on small networks, each optimizer still ends with a larger margin in its own norm than the optimizers of the other norms do, with ReLU as well as with smooth units ([[Small homogeneous networks trained by different optimizers reach the largest margin in the norm of their own optimizer]]).

The loss and the optimizer conditions are conditions on the loss function and on the step size, and the result does not depend on the architecture beyond the homogeneity of the output. The statement is about the direction the training reaches, not about the test error it reaches; no claim here is a generalization bound.

## Relation to other ideas

On separable data, plain gradient descent on the logistic loss drives the norm to infinity and the loss to zero, so the training loss alone cannot distinguish one separating direction from another. What does distinguish them is the direction the normalized parameters approach, and this page is about that direction for networks whose output is homogeneous in the parameters.

The companion page [[Implicit bias of gradient descent]] states the linear case: a linear predictor on separable data, with logistic loss, converges in direction to the maximum-margin direction. This page carries the same preference to the homogeneous-network case, where the normalized parameters approach directions that are stationary points of a margin-maximization problem rather than a single maximum-margin point, and where the rates of the loss and the norm depend on the order of homogeneity.

The margin-maximization problem itself is stated in [[Maximum-margin problem for homogeneous networks]], and the conditions the result asks of the network, the loss and the optimizer are stated in [[Homogeneous network training conditions]], [[Exponential loss]], [[Gradient descent (definition)]] and [[Gradient flow (definition)]].
