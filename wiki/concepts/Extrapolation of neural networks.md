---
type: concept
summary: What a trained network computes outside the support of its training data, and why a ReLU network becomes linear there.
home: "[[Generalization]]"
prerequisites: ["[[Neural tangent kernel]]", "[[Multilayer perceptron]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Outside the support of its training data a network computes a function whose shape is fixed by its activation and whose coefficients are fixed by training: a ReLU network becomes affine along every ray from the origin, so it cannot follow most nonlinear targets, and a two-layer one trained in the kernel regime extrapolates a linear target when the training support meets every ray.

**Extrapolation** is what a trained network computes on inputs outside the support of the training distribution. It is the extreme case of [[Distribution shift]]: the test distribution is supported where the training distribution has no mass, so the training sample says nothing directly about the answer. The question matters wherever a model is used beyond the range of its data — a language model asked for a longer sequence than it was trained on ([[Length generalization]]), a regression model queried outside the interval in which it was measured.

The page states what theory says for feedforward networks: the far-field shape of a network with a rectified linear or a tanh activation, what training selects there in the kernel regime, and one observation of what trained deep networks do in practice.

## Intuition

A ReLU network is a piecewise-linear function. Its linear pieces are the regions on which the set of active units — the units whose pre-activation is positive — does not change. Far from the origin along a ray, that set stops changing, because each pre-activation grows linearly with the distance and its sign settles. The network is then exactly affine along the ray, and the affine function is the one its active units define. A network with a saturating activation behaves the same way for the same reason: far out, every tanh unit has saturated at $+1$ or $-1$, so the output is constant.

Training does not change that shape; it chooses the slope, or the constant, through the weights. That is why it is usually wrong for a nonlinear target: the far field of a ReLU network is a line, and a line cannot turn back to follow a period, a parabola or a square root. The linear pieces near the data may fit the target well, but the piece that continues outside is fixed by the active units at the edge of the data, not by the target.

## The smallest model that shows it

Take one input, one hidden layer of ReLU units and an output that is a weighted sum of the units. Along the ray $x = z$ with $z > 0$, unit $j$ has pre-activation $w_j z + b_j$. Once $z$ exceeds the largest ratio $|b_j| / |w_j|$ over the units with $w_j \neq 0$, the sign of every pre-activation is the sign of $w_j$, so the active set is fixed. The output is then

$$f(z) = \Bigl(\sum_{j:\, w_j > 0} a_j w_j\Bigr) z + \sum_{j:\, w_j > 0} a_j b_j ,$$

a line whose slope and intercept are set by the weights of the active units. A network trained on $\sin(x)$ on an interval therefore leaves the interval along whatever line its active units happen to define, and that line cannot follow the period. The same argument with tanh units gives a constant instead of a line: each unit saturates, and the output is a fixed vector.

> [!proof]- Why the active set settles
> Each pre-activation is affine in $z$, so each sign is constant for $z$ beyond the point at which that pre-activation changes sign. There are finitely many units, so the last such point bounds the region in which the active set can still change. Beyond it, the network is affine. This is the argument of [[liu2020neural]] for Theorem 1, and it needs nothing of the weights except that they are fixed.

## Formal statement

![[Extrapolation error]]

The far-field shape is fixed by the activation alone, whatever the weights and whether or not the network was trained.

![[A ReLU network is asymptotically linear along every ray from the origin]]

![[A tanh network tends to a constant along every ray from the origin]]

Training fixes the coefficients. For a two-layer ReLU network in the neural tangent kernel regime, the next result gives the rate at which the linear behaviour sets in, and the one after it says when the line that training picks is the target itself.

![[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]]

![[A ReLU network extrapolates a linear target when the training support meets every ray]]

## Evidence and limits

The first two results hold at any weights, trained or not, and give no rate: the distance at which the affine or constant behaviour begins depends on the weights and on the direction. The next two are for two layers in the neural tangent kernel regime — infinite width, the NTK parameterization, gradient flow and the squared loss — and the second of them is asymptotic in the sample size. Neither is proved for a deeper network.

The condition on the training distribution is not a formality. A distribution whose support is confined to a cone that does not contain every direction, such as one with a coordinate constrained to be positive, violates it, and then the theorem gives no guarantee for a linear target. What the theorems do not cover is a deep network trained in the rich regime, where the features themselves move.

A different kind of evidence comes from trained deep networks observed directly. In the experiments of the source, the predictions of trained networks move towards a single constant as the inputs move away from the training distribution, rather than becoming an arbitrary function:

![[Predictions on out-of-distribution inputs revert to the optimal constant solution]]

Both report that far from the data the prediction is simple: a line, a constant, or the constant that minimizes the training loss. They differ in what they measure: the theorems are about the function a network computes at fixed weights, the observation about the average prediction over a test distribution, across architectures and losses.

## Relation to other ideas

Extrapolation is the extreme end of [[Distribution shift]]: the definition fixes a test distribution outside the training support, and the extrapolation error is an expectation over that distribution, so it is a property of the model and of that distribution together.

The far-field behaviour is a property of the architecture, so it belongs with the [[Inductive bias of architectures]]. Encoding the nonlinearity of a task in the architecture or the input features is the route that [[xu2021how]] proposes for networks that do extrapolate algorithmic tasks. [[liu2020neural]] do this for a periodic target by replacing the activation with a periodic one.

In the kernel regime the trained network is a kernel machine, and the [[Neural tangent kernel]] is what makes the trained case analyzable: the features of the kernel are what become linear along a ray. [[Length generalization]] is the same question for sequence models, with the input length as the coordinate that leaves the training range.
