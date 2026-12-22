---
type: model
aliases: [Two-layer network model, Shallow network]
summary: "A network with one hidden layer: the smallest architecture whose training has two exact limits, the kernel limit and the mean-field limit, and which of them holds is a question about the training rule."
home: "[[Model systems]]"
prerequisites: ["[[Random features model]]", "[[Linear regression]]"]
frameworks: ["[[Mean-field limit]]", "[[Neural tangent kernel]]"]
explains: ["[[spectral bias]]"]
review: draft
---

> [!claim]
> A network with one hidden layer is the smallest network that is non-linear and still has two exact descriptions of its training: the kernel limit, in which the network stays near its initialization, and the mean-field limit, in which it does not. What the two-layer network reproduces is the choice between them, and nothing about a deeper network follows from either.

The **two-layer network** is one hidden layer of non-linear units whose outputs are averaged into the prediction. It sits between the two model systems that bracket it: the [[random features model]] has a hidden layer that never moves and is linear in what is trained, and the [[Linear regression|linear model]] has no hidden layer at all. In the two-layer network the first layer is trained, so a result about it can say something about [[feature learning]] rather than about a fixed set of features, and it is still small enough for the training rule to be solved. That is why the mean-field and the lazy picture are both proved for it, and why the two pictures meet here.

```widget
id: spectral-bias-kernel-flow
caption: A target on the circle that is the sum of three sine waves, of frequencies 2, 6 and 14, and the function of an infinitely wide two-layer ReLU network at a chosen training time. Each frequency is learned at the rate of its eigenvalue of the [[neural tangent kernel]] ([[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]]), and the eigenvalues fall as the frequency rises, in line with [[Lower-degree spherical harmonics have larger neural tangent kernel eigenvalues on the unit sphere]]. The curve is the closed form of kernel gradient flow with the limiting kernel; no network of finite width is trained.
```

## Definition

![[Two-layer network (definition)]]

Two layers of trainable weights and no more. [[Two-layer ReLU network (definition)]] is the case this wiki states most often, with the positive part of its argument as the activation; [[committee machine|a committee machine]] is this network with its second layer fixed.

## Why theory uses it

- **Two exact limits, one object.** For this architecture both of the exact descriptions of training can be proved: kernel regression, which holds while the parameters stay near their initialization, and a flow of distributions over parameters, which holds once they move. On a deeper network neither is available in the same form, so the two-layer network is where the difference between them can be measured rather than argued.
- **The features move, and can be watched.** Unlike the [[random features model]], the first layer is trained here. The state of the trained network is the empirical distribution of its parameters, and that distribution has a limit of its own, so feature learning has an object to write down.
- **A convex problem underneath.** Written as a functional of the distribution of the parameters, the population risk of the square loss is a quadratic function of that distribution, so training can be read as a flow in a space of distributions instead of in $\mathbb{R}^{mD}$.

![[The mean-field risk is convex in the distribution of neurons]]

## What it reproduces

**A flow of distributions.** With the average in front of the sum held fixed, the empirical distribution of the parameters of a network trained by [[One-pass SGD]] follows a deterministic flow as the width grows, with an explicit error term.

![[SGD converges to the distributional dynamics of a two-layer network]]

The limit is a gradient flow of the risk in the Wasserstein metric.

![[The many-particle limit is a Wasserstein gradient flow]]

The same source proves that the limit is then a global minimizer of the objective, under an initialization condition and again assuming that the flow converges.

![[A separating particle gradient flow converges to a global minimizer]]

Under the assumptions of [[rotskoff2022trainability]], the function the flow computes reaches the target, provided the flow converges to some limit at all: the source states its global convergence result conditionally, because it cannot rule out that the dynamics loses mass at infinity.

![[Gradient descent in the mean-field limit reaches the target]]

The finite network differs from the flow by $m^{-1/2}$, and the same source shows those fluctuations heal only at long times.

**A worked example.** For a target that separates two isotropic Gaussians, the risk of the finite-width network trained by SGD reaches the best risk over all parameters, for a number of steps linear in the dimension and independent of the width.

![[SGD trains a two-layer network to classify isotropic Gaussians]]

The source proves the same conclusion for anisotropic Gaussians, where the network has to pick a relevant subspace out of many equivalent directions, and shows that a better activation makes the relevant feature easier to reach.

**The kernel limit.** Held near its initialization, the same network is kernel regression, and each direction of the input is then learned at the rate set by its own eigenvalue of the kernel.

![[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]]

On the sphere the eigenfunctions are the [[spherical harmonics]], their eigenvalues fall with the degree, and the low-degree components of a target are fitted first.

![[Lower-degree spherical harmonics have larger neural tangent kernel eigenvalues on the unit sphere]]

That ordering is the [[spectral bias]], which the figure at the top of the page shows for a target of three frequencies on the circle. The time it takes grows with the frequency of the target, as the source predicts and its experiments measure.

![[Convergence time of a two-layer network grows with the frequency of the target]]

Two further facts about the lazy network concern what it can hold rather than how fast it moves. Without a bias term it has no odd frequencies above one at all, so a target built from them is outside the class it can represent.

![[A bias-free two-layer ReLU network cannot represent odd frequencies above one]]

And on a finite sample it is flexible enough to fit any labelling, with $2n + d$ weights for $n$ points.

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

**Learning in stages.** Neither limit is needed to see a two-layer network learn one part of its target after another, and in a few settings the stages are proved for training as a whole. From a vanishing initialization, on orthonormal inputs, the units of a ReLU network switch on one at a time.

![[Gradient flow on orthonormal data adds one ReLU unit at a time as the initialization vanishes]]

The width is fixed here, and a width of the order of the logarithm of the sample size is enough to fit the sample with high probability. The path ends [[On orthonormal data the saddle-to-saddle path of a ReLU network ends within a constant factor of the least norm|within a constant factor of the least norm]] of the parameters that fit it. This is the nonlinear case of the [[saddle-to-saddle dynamics]].

A small initialization is not necessary. For a target that depends on several orthogonal directions of a Gaussian input, a wide network learns in three stages from an ordinary start.

![[From an ordinary initialization a two-layer network learns orthogonal directions in three stages by Hermite degree]]

Stages also come from two speeds of learning. When the second layer moves much faster than the first, a network of infinite width learns the constant part of a [[Single-index models|single-index]] target and then its linear part, at explicit times ([[With a fast second layer a two-layer network learns the constant and then the linear part of a single-index target]]). What follows is known only at its start, and only for simplified equations: [[The parts of a target that a fast-slow two-layer network has learned constrain how it starts on the quadratic part|the parts already learned constrain how the weights move next]].

The number of stages can grow with the input dimension. For a target that is a sum of many functions of one direction each, online SGD learns [[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights|each direction at a sharp time of its own]], and [[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights|quadratic networks]] behave in the same way. If the weights of the directions follow a power law, the many small stages add up to a power law of the risk: [[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it]].

**A choice among networks that fit equally well.** Many two-layer networks compute the same function. When SGD runs on one fixed sample, which of them does it find? For a linear target without noise the answer is proved for training from a small start until the network fits.

![[SGD on single examples of a fixed sample turns every ReLU unit to the line of a linear teacher before it fits]]

The data do not ask for aligned units: from width four on there are networks that fit just as well with all units at any other angle below a right one. How much each unit contributes is not set by the data either. [[The start decides how SGD shares a linear teacher among the units of a ReLU network|The start decides it]].

**Where the two limits part.** The kernel picture holds while the parameters barely move; the mean-field picture is about training that moves them. [[chizat2019lazy]] measure what happens to a network that leaves the first: on convolutional networks, training past the linear regime costs accuracy.

![[Lazy training degrades the accuracy of convolutional networks]]

## What it leaves out

- **Depth.** Every statement above is about one hidden layer. This wiki keeps the question of what depth adds apart, as [[Role of depth in feature learning]] does.
- **Which limit a network follows.** The two groups of results are about different training rules and different initializations, and neither says which one a network of finite width follows in practice. For SGD on fresh examples, [[SGD on a two-layer network stays near its limit equations up to an error that grows exponentially with time|one bound]] covers wide networks and networks in high dimension together, but it is empty after a time of the order of the logarithm of the sizes. [[Lazy training]] is the condition under which the kernel group holds, and [[Limitations of the kernel regime]] collects what it cannot reach.
- **The data of practice.** The results take isotropic or Gaussian inputs, a uniform measure on a sphere, or a finite sample, and a target the network can represent. Image data, labels produced by another network and the interaction of several layers are outside all of them.
- **Optimization is assumed, not derived.** [[Gradient descent in the mean-field limit reaches the target]] assumes that the flow converges, and the finite-width statements assume a width large enough for the step counts and the error terms they name. Whether the flow does converge, and how long it takes, the source leaves open. The results on learning in stages and on the choice among networks that fit do prove what is reached and when, each for a special target or special inputs.
- **Finite steps over long times.** Gradient flow describes SGD with small steps over a fixed time. Over longer times it can be wrong already for two ReLU units: [[After long pretraining SGD fails for exponentially long on a task that gradient flow learns]].

## See also

- [[Two-layer ReLU network (definition)]] — the same network with the positive part as its activation.
- [[Mean-field limit]] — the framework the first group of results uses.
- [[Neural tangent kernel]] — the framework the second group uses.
- [[Committee machine]] — the second layer fixed, so that only the readout is trained.
- [[random features model]] — the first layer frozen, so that nothing non-linear is trained.