---
type: concept
summary: "The scaling under which a network behaves as its linearization around initialization."
home: "[[Training dynamics]]"
prerequisites: ["[[Lazy and rich regimes]]"]
frameworks: ["[[Neural tangent kernel]]", "[[Mean-field limit]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A network trains lazily when the scale that multiplies its output is large enough for the differential of the model to stay nearly constant while the loss falls: training then follows the linearization at initialization, and the model behaves as a linear method in the fixed feature map of its differential at initialization.

**Lazy training** is the regime in which a non-linear parametric model behaves like its linearization around initialization: the parameters move, but the feature map of the model barely changes, and the trained model is the one the first-order Taylor expansion at initialization predicts. [[chizat2019lazy]] gave the criterion that decides when this happens. It is a quantity at the initialization, the [[Inverse relative scale]], that measures how much the differential of the model changes relative to how much the loss falls: when it is much smaller than one, training stays in the linearization. The criterion explains the scalings under which networks are known to train lazily — a large output scale and a large initialization variance — and it separates the lazy regime from the [[Mean-field limit (definition)|mean-field limit]] by the single product of the width and the output scale; the laziness of standard initialization is a result of [[jacot2018neural]] that the paper recalls (Section 3.2). The same paper shows the cost of the regime: a network trained in it is a linear method, and on CIFAR-10 the widened linearized VGG-11 and ResNet-18 fall far short of the same widened architectures trained non-lazily. The two ends of the spectrum, and what each selects, are the subject of [[Lazy and rich regimes]]; this page is about the lazy end and the scaling that puts a run in it.

## Intuition

Training moves the parameters, and the parameters move the output: the chain rule writes the change of the output as the inner product of the parameter change with the differential of the model at the current parameters — the feature map of the model. If the feature map barely changes while the loss falls a long way, the dynamics of the model are the dynamics of a linear model in that fixed feature map, and every result about linear models applies to the network. That is lazy training.

The source measures "barely changes" with one comparison made at the initialization. One gradient step lowers the loss by a relative amount about the square of the norm of the gradient over the loss; over the same step the differential of the model changes by a relative amount at most the norm of the gradient times the norm of the second differential over the norm of the differential. Laziness is the case in which the first is much larger than the second, which for the [[Squared loss|square loss]] reduces to

$$\kappa_h(\theta_0) = \lVert h(\theta_0) - y^\star \rVert \, \frac{\lVert \mathrm{H}h(\theta_0) \rVert}{\lVert \mathrm{J}h(\theta_0) \rVert^2} \ll 1 ,$$

the [[Inverse relative scale]] of the model: the distance from the initial output to the target, times the curvature of the model relative to the square of its sensitivity. The quantity is small when the initial output is close to the target and the model is nearly linear there; the source notes it is sufficient but not necessary for laziness.

Two ways make it small, and they are the two ways the source reaches the regime. The first is a scale: multiply the output of the model by $\alpha$ and the criterion falls like $1/\alpha$ while the initial output stays bounded, so a large output scale makes the model lazy ([[Large output scale]]). For a [[Homogeneous network|homogeneous]] model of order $q$, scaling the output by $\alpha$ is the same as scaling the initialization by $\alpha^{1/q}$, so the variance of the initialization is another dial of the same criterion: a two-layer ReLU network with random weights of variance $\tau^2$ trains lazily for large $\tau$, interpolating its data with a small displacement in parameter space and finding none of the true features. The second way is the architecture of the sum: in a [[Two-layer network with an output scale|sum of two-layer networks]] with centered units, the norm of the initial output becomes negligible in front of the scale as $m$ grows, due to the statistical cancellations that follow from $\mathbb{E}\,\varphi(\theta_i) = 0$, and the criterion is bounded by $m^{-1/2} + (m\,\alpha(m))^{-1}$, so any scaling with $m\,\alpha(m) \to \infty$ is lazy ([[Sum of two-layer networks with an output scale reaches the lazy regime]]). The critical scaling $\alpha(m) = 1/m$ holds the product at one and is the [[Mean-field scaling|mean-field scaling]], at which the dynamics converge to the mean-field limit instead.

> [!notation]
> - $q$ — the order of homogeneity of the model: multiplying all its parameters by a factor $\lambda$ multiplies its output by $\lambda^q$ ([[Homogeneous network]]).
> - $\tau$ — the standard deviation of the random weights at initialization; the source writes `τ` for it.

What laziness buys and what it costs is the same fact seen from two sides. A linear model is well understood: for a strongly convex loss the lazy flow converges to the minimizer of the loss and, uniformly in time, stays within $O(1/\alpha)$ of the linearized flow ([[Training a strongly convex loss in the lazy regime converges linearly]]). But a linear method with fixed features is a weak learner: the source's teacher-student experiment shows the lazy network interpolating without recovering the generating features, and its CNN experiment shows the accuracy falling as the scale grows.

## The smallest model that shows it

The two-layer network with an output scale, $h_m(w) = \alpha(m) \sum_{i=1}^{m} \varphi(\theta_i)$ with centered units, is the smallest model that shows the whole transition, because its criterion is explicit: the expected [[Inverse relative scale]] is bounded by $m^{-1/2} + (m\,\alpha(m))^{-1}$, so the width and the scale enter only through the product $m\,\alpha(m)$. With $\alpha(m) = 1/\sqrt{m}$ the product grows and the model is lazy at every large width; with $\alpha(m) = 1/m$ it stays at one and the model is not. The source measures this on a teacher-student task with a three-neuron two-layer ReLU teacher and a two-layer ReLU student trained on the square loss: the $1/\sqrt{m}$ scaling reaches lazy training with a test error that worsens as $m$ grows, while the $1/m$ scaling keeps the test error relatively close to zero for large $m$ (Section 3.1, Figure 2(a) of [[chizat2019lazy]]).

The same model shows that laziness is not width. The variance of the initialization is another dial: for a homogeneous model, multiplying the initialization by $\lambda$ multiplies the output scale by $\lambda^q$, so a network with random weights of variance $\tau^2$ enters the lazy regime as $\tau$ grows, with the initial output of bounded norm. The source's Figure 1 shows a two-layer ReLU network trained this way: for large $\tau$ the trajectory interpolates the observations with a small displacement in parameter space, none of the three generating neurons is identified, and the generalization plateaus at the performance of the linearized model.

## Formal statement

The criterion is a sufficient condition at the initialization. Its link to the training dynamics is a theorem of the source for the square loss: the relative gap between the trained model and its linearization grows only as the square of the number of steps divided by the output scale.

![[Scaling the output of a model with a square loss stays close to its linearization]]

The basic bound holds for any loss and any finite horizon: with the output zero at initialization, a large scale keeps the trained gradient flow within $O(1/\alpha)$ of its initialization and within $O(1/\alpha^2)$ of the linearized flow, whatever the loss.

![[Scaling the output of a model makes its gradient flow track the linearization]]

Under a strongly convex loss the lazy flow also converges: over-parameterized models converge linearly to the global minimizer of the loss, and under-parameterized ones to a local minimum.

![[Training a strongly convex loss in the lazy regime converges linearly]]

![[The lazy gradient flow of an under-parameterized model converges to a local minimum]]

For two-layer networks the criterion decides the regime from the scaling alone.

![[Sum of two-layer networks with an output scale reaches the lazy regime]]

The conditions these results rest on are the large output scale, the zero output at initialization and the gradient flow:

![[Large output scale]]

![[Centred initialization]]

![[Gradient flow (definition)]]

## Evidence and limits

**The regime is proved to be weak on two architectures.** On CIFAR-10, scaling the output of VGG-11 until the stability of activations indicates a linearized regime drops the test accuracy well below the standard network, and the widened linearized models reach 61.7% (VGG-11) and 56.7% (ResNet-18) against 89.7% and 91.0% for the standard ones.

![[Lazy training degrades the accuracy of convolutional networks]]

The authors read this as showing that the linearized model is not sufficient to explain the good performance of these architectures at $\alpha=1$, and they stress that wide networks with standard initialization do reach the lazy regime as their sizes grow — those which perform well are far from that asymptotic behavior (Section 3.2 of [[chizat2019lazy]]).

**The criterion is sufficient, not necessary.** Lazy training can occur where the [[Inverse relative scale]] is large; Eq. (1) of the source only guarantees it (Section 1.2 of [[chizat2019lazy]]). A model can leave the linearization slowly, or the loss can fall in a way the comparison at the initialization does not see.

**The bounds hide constants.** The $O(1/\alpha)$ bounds of [[Scaling the output of a model makes its gradient flow track the linearization]] hold on a finite horizon with constants that may depend exponentially on the horizon; only for the square loss is the dependence on the horizon polynomial, through [[Scaling the output of a model with a square loss stays close to its linearization]]. The two-layer bound is an expectation at a random initialization, not a statement about every initialization.

**The results are for gradient flow.** The theorems describe the continuous-time dynamics of the scaled objective, which the source presents as an approximation of gradient descent and stochastic gradient descent with small enough step sizes; the CNN experiment of Section 3.2 runs mini-batch SGD and the teacher-student experiment of Section 3.1 runs gradient descent (and SGD on the population risk in Figure 2(b)).

**What the regime does not explain.** The source is explicit that lazy training is not the mechanism behind the successes of neural networks on difficult high-dimensional tasks: the phenomenon that defies understanding is the one seen when the parameters do move (Section 4 of [[chizat2019lazy]]). What the lazy regime selects among interpolating solutions, and why the rich regime can do better, is the subject of [[Lazy and rich regimes]].

## Relation to other ideas

- [[Lazy and rich regimes]] frames the lazy end as one end of a spectrum whose other end is feature learning; this page is the lazy end and the criterion that puts a run in it.
- The [[Neural tangent kernel]] is the kernel of the lazy regime: the linearized model of a network at initialization is kernel regression in that kernel, and for two-layer networks the source shows the linearization is a [[Random features model|random features model]] (Appendix A.2 of [[chizat2019lazy]]).
- The [[Mean-field limit]] is the other scaling of the same family: [[Mean-field scaling]] is the critical scaling $\alpha(m) = 1/m$ at which the product $m\,\alpha(m)$ stays at one and the dynamics converge to the mean-field limit instead of the linearization.
- [[Parametrizations and scaling limits]] collects how the scalings chosen for initialization and learning rates decide which limit is reached; the criterion of [[Inverse relative scale]] is the quantity those scalings move.
- [[Infinite-width limits]] is the framework in which the standard $1/\sqrt{m}$ scaling of initialization is proved lazy as the widths grow; this page states the criterion behind that fact and the two-layer bound that quantifies it.
