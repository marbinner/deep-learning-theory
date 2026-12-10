---
type: concept
summary: A mean-field theory of how the squared size of the activations and the correlation between two inputs propagate through a wide random network at initialization, and of the depth over which they survive.
home: "[[Optimization]]"
prerequisites: ["[[Multilayer perceptron]]"]
status: partial
review: draft
---

> [!claim]
> In a wide random network at initialization the squared size of the activations and the correlation between two inputs obey one-dimensional maps in the depth, and the depth over which correlations survive diverges on a single line in the plane of weight and bias variances.

A network at initialization is a random function, and whether it can be trained depends on whether information about the input reaches its last layer and whether information about the error reaches its first. **Signal propagation at initialization** is the mean-field theory of that question. In the limit of wide layers the average over the units of a layer of the squared preactivation, and the correlation between the preactivations of two inputs, become deterministic functions of the depth, given by two recursions that depend on the activation and on the variances of the weights and biases alone. [[poole2016exponential]] introduced the two recursions and read an order-to-chaos transition off them; [[schoenholz2017deep]] turned the recursions into depth scales that bound how deep a random network can be trained. The account below follows those two papers.

## Intuition

Consider one input passed through the network. Each layer multiplies the preactivation by a random weight matrix, which on average multiplies its squared length by the weight variance, and then applies the nonlinearity. [[poole2016exponential]] report that for a monotone activation the resulting map from the length of one layer to the length of the next is increasing and concave, and that its intersections with the identity are its fixed points: lengths at which the signal neither grows nor shrinks with depth. In their simulations the squared length reaches such a point within about four layers, whatever it starts from.

Now pass two inputs through the same network. Their preactivations are correlated, and the correlation changes with depth in the same way. [[poole2016exponential]] describe the outcome as a competition between the weights and the nonlinearities, which decorrelate the two inputs, and the biases, which correlate them. When the biases win, the correlation of any two inputs rises to one and the two become more alike with depth; that is the *ordered* phase. When the weights win, the correlation falls to a fixed point below one and the two become less alike; that is the *chaotic* phase. The line between them is where a small difference between the two inputs is neither amplified nor damped by one layer, which is the [[Order-to-chaos transition|order-to-chaos transition]].

The two phases are not symmetric in what they cost. [[schoenholz2017deep]] argue that a deep network can carry a signal to its output only if the correlations do not decay in a few layers, and the depth over which they decay is the [[Correlation depth scale|correlation depth scale]], which is finite on both sides of the transition and grows without bound as the transition is approached. The source argues from this that initializations which keep signals at their scale, near the transition, are the ones that make very deep networks trainable.

## The smallest model that shows it

The smallest model in which the argument can be followed is a fully connected network of arbitrary depth, wide enough that the average over the units of a layer equals its expectation, with independent Gaussian weights and biases. That setting is the condition of [[schoenholz2017deep]] and of [[poole2016exponential]], and the wiki records it as the [[Gaussian initialization of a fully connected network|Gaussian initialization]] and as [[Wide hidden layers|wide hidden layers]].

The first object is the size of the signal.

![[Squared length of a layer at initialization]]

For a bounded activation the length map has a fixed point for every pair of variances ([[The squared length of a random network approaches a fixed point with depth]]). For the hyperbolic tangent with no biases, [[poole2016exponential]] report that the only fixed point is zero while the weight variance is below one, so that the network shrinks its inputs to the origin, and that a second, nonzero fixed point appears above one and is stable.

The second object is the relation between two inputs.

![[Correlation of two inputs after l layers]]

Whether the correlation of two inputs rises to one or falls below it is decided by the slope of the map at a correlation of one: below one the fixed point at one attracts, above one it repels. For the hyperbolic tangent the slope has no closed form, and [[poole2016exponential]] obtain the phase diagram by numerical integration (their fig. 2D), as [[schoenholz2017deep]] do for the same diagram (their fig. 1a).

## Formal statement

The transition itself is the property that the two phases are separated by one line.

![[Order-to-chaos transition]]

The depth over which a correlation survives is a number of layers, and it is the quantity that a practitioner can compare with the depth of a network.

![[Correlation depth scale]]

The two results of the theory are that the squared length converges to its fixed point, and that the correlation does so at a scale that diverges at the transition.

![[The squared length of a random network approaches a fixed point with depth]]

![[Correlations between inputs decay with depth at a scale that diverges at the order-to-chaos transition]]

The same expansion applies to the error signal carried backwards, and it gives the same critical line, with the opposite reading.

![[Gradient depth scale]]

![[Gradient signals vanish or explode with depth according to the phase]]

## Evidence and limits

The theory is a mean-field theory. Each layer's preactivations are replaced by a Gaussian with the same first two moments, and [[schoenholz2017deep]] take that approximation as given (Section 2). The backpropagation half adds a second approximation, that the weights used in the backward pass are independent of those used in the forward pass, which the source compares to work on feedback alignment (Section 4). The source gives no error bound for either approximation at finite width.

The papers test the predictions on random networks of finite width. [[schoenholz2017deep]] measure the layer-by-layer gradient norm on a network of depth $240$ and width $300$ with a cross-entropy loss on MNIST and report exponential growth or decay over many orders of magnitude, with the predicted depth scale (their Section 4 and fig. 4). The prediction that matters most for training is the subject of an observation rather than a theorem.

![[Deep random networks are trainable when their depth is at most a multiple of the correlation depth scale]]

Dropout is the case in which the transition disappears; [[schoenholz2017deep]] describe it as offering a test of which of the two depth scales is the one that governs training.

![[Dropout removes the order-to-chaos transition]]

Three limits are stated by the sources themselves. The framework needs the length map to have a fixed point, which [[schoenholz2017deep]] say fails for unbounded activations such as the rectifier, where there are phases in which the recursion has no fixed point (Section 6). The analysis is of fully connected feed-forward networks, and the source says that it will need to be extended to structured weight matrices such as those of convolutional networks (Section 6). And the statement that a network is trainable when its depth is not much larger than the correlation depth scale is a hypothesis that the source tests on four training setups; it is not proved, and the source says that it would be interesting to understand why it holds (Section 5).

What the theory does not say is as important. Every statement above about the theory is about the network as it is drawn, before any training step; the observation about trainability above is about training runs. [[poole2016exponential]] present the ensemble of random networks as a null model against which trained networks can be compared (their Section 7), and nothing in either paper says that the depth scales of a trained network are those of its initialization.

## Relation to other ideas

The recursion for the squared length is the diagonal of the recursion that gives the covariance of the [[Neural network Gaussian process]]. [[schoenholz2017deep]] make the connection explicit: the covariance between two inputs after $l$ layers is related to the kernel of the Gaussian process induced by the network, so the cases in which the correlation propagates are the cases in which that process is well defined (Section 6).

The theory is the mean-field account behind three subjects that the wiki treats separately. [[Initialization schemes]] are rules for choosing the variances so that signals keep their scale from layer to layer. [[Vanishing and exploding gradients]] are the two sides of the gradient depth scale. [[Dynamical isometry]] is a condition on all of the singular values of the Jacobian, where the slope of the correlation map is one number that the layer-wise average gives.

[[poole2016exponential]] use the same transition for a different purpose: they show that in the chaotic phase the Euclidean length of a one-dimensional manifold in input space grows exponentially with depth, that its extrinsic curvature approaches a fixed point so that the length of its image under the Gauss map also grows, and that the normalized curve length of a shallow network with a bounded dynamic range grows at most as the square root of its width (their Theorem 1). In their account the transition is therefore also a transition in expressivity, and the [[Edge of chaos|edge of chaos]] is that line.
