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

**Extrapolation** is what a trained network computes on inputs outside the support of the training distribution: the test distribution is supported where the training distribution has no mass, so the training sample says nothing directly about the answer, and [[xu2021how]] measure it with the [[Extrapolation error]] (Definition 1).

The page states what the sources prove and observe: the far-field shape of a ReLU or tanh network at any weights, the linear extrapolation of a two-layer network trained in the kernel regime and when it learns a linear target, one definition of the extrapolation error, and one observation of what trained deep networks do in practice.

## Intuition

A ReLU network is a piecewise-linear function. Its linear pieces are the regions on which the set of active units — the units whose pre-activation is positive — does not change. Far from the origin along a ray, that set stops changing, because each pre-activation grows linearly with the distance and its sign settles. The network is then exactly affine along the ray, and the affine function is the one its active units define. A network with a saturating activation behaves the same way for the same reason: far out, the first hidden layer's pre-activations grow without bound, each of its tanh units tends to $+1$ or $-1$, and the layers after it are continuous maps of that vector, so the output tends to a constant.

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

The first two results hold at any weights, trained or not, and give no rate. The next two are for two layers in the neural tangent kernel regime — infinite width, the NTK parameterization, gradient flow and the squared loss — and the second of them is asymptotic in the sample size.

The condition on the training distribution is not a formality. A distribution whose support is confined to a cone that does not contain every direction, such as one with a coordinate constrained to be positive, violates it, and then the theorem gives no guarantee for a linear target. The source reports that its experiments confirm the linear extrapolation across networks with different depths, widths, learning rates and batch sizes, and that its proof technique potentially extends to deeper networks.

A different kind of evidence comes from trained deep networks observed directly. In the experiments of the source, the predictions of trained networks move towards a single constant as the inputs move away from the training distribution, rather than becoming an arbitrary function:

![[Predictions on out-of-distribution inputs revert to the optimal constant solution]]

[[liu2020neural]] prove the line and the constant for a network at any fixed weights; [[xu2021how]] proves the linear extrapolation in the kernel regime; [[kang2023deep]] observe the constant.

## Relation to other ideas

Extrapolation is measured by the extrapolation error: the expected loss of the model over a distribution on the inputs outside the support of the training data ([[xu2021how]], Definition 1).

The far-field behaviour follows from the activation alone, at any weights: [[liu2020neural]] write that one can hypothesize that the properties of the activation functions are carried over to the property of the neural networks. Encoding the nonlinearity of a task in the architecture or the input features is the route that [[xu2021how]] proposes for networks that do extrapolate algorithmic tasks. [[liu2020neural]] do this for a periodic target by replacing the activation with a periodic one, the [[Snake activation]].

In the kernel regime the trained network is a kernel machine, and the [[Neural tangent kernel]] is what makes the trained case analyzable ([[xu2021how]], Definition 2).
