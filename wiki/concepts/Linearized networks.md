---
type: concept
summary: "The first-order Taylor expansion of a network in its parameters at initialization, which wide networks follow during training."
home: "[[Training dynamics]]"
prerequisites: ["[[Neural tangent kernel]]", "[[Lazy training]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A wide network trained by gradient descent moves its parameters so little that its output is that of its first-order Taylor expansion at initialization: a model that is linear in the change of the parameters (affine in the parameters) and not usually linear in the inputs, whose training is kernel gradient descent with a kernel fixed at initialization.

**Linearized networks** are the models obtained by replacing a network with its first-order Taylor expansion in its parameters at initialization. The parameters still move, but the feature map — the gradient of the output with respect to the parameters — is frozen at its initial value, so the model is affine in the parameters and its training on the [[Squared loss|squared loss]] is solved by a matrix exponential in the [[Neural tangent kernel (definition)|neural tangent kernel]]. The linearized network is the model whose training the [[Neural tangent kernel]] governs in the infinite-width limit, and it is the model that a network is close to in the [[Lazy training|lazy regime]]. [[lee2019wide]] report that wide fully connected, convolutional and residual networks follow it closely at finite width, and prove that at infinite width the difference vanishes uniformly in time for fully connected networks; for the convolutional and residual networks the agreement is only empirical. The same paper notes that the linearized dynamics can be viewed as a [[Random features model|random features]] method whose features are the gradients at initialization. The simplification is also a limitation: a linearized network is a kernel method, and [[ghorbani2021linearized]] report, citing Mei, Bai and Montanari (2016), that on the network side a one-neuron network trained by gradient descent learns the one-neuron target from $n \ge C\,d\log d$ samples with error of order $(d\log d)/n$, while no rotationally invariant kernel method learns that target at a sample size between consecutive powers of the dimension.

```widget
id: spectral-bias-kernel-flow
caption: The function of a wide ReLU network in the infinite-width limit, trained by gradient flow on half the mean squared error from the zero function, along the circle at a chosen training time. Each component of the target is fitted with the factor of the closed form in [[Gradient flow on a linearized network with the squared loss has a closed form]] at the rate of its eigenvalue of the limiting [[Neural tangent kernel (definition)|neural tangent kernel]], so the components with larger eigenvalues arrive first, and the curve at a finite training time is the sum of the components with their factors. The curve is computed from the closed form; no network of finite width is trained.
```

## Intuition

Training moves the parameters, and the parameters move the output. To first order in the parameter change, the change of the output is the inner product of that change with the gradient of the output with respect to the parameters. That gradient is the feature map of the model: it says how a unit of parameter change moves the function at each input. If the feature map barely changes while the loss falls a long way, then the output is governed by a linear model in the features it started with, and the dynamics of the model are the dynamics of a linear model.

Wide networks make this happen for a reason that [[lee2019wide]] describe. In the parameterization in which the weights of a layer are scaled by the inverse square root of the width, the update to any single weight vanishes as the width $m$ grows, and so does the change of any hidden activation. There are $m$ units, however, and their contributions add up to a finite change of the output, which is what training must produce. The net effect is that the output changes while the gradient at which it is evaluated stays at its initial value.

Once the feature map is fixed, the training equation is linear. The change of the output on the training inputs is minus the product of the tangent kernel at initialization with the error, so in the eigenbasis of the kernel matrix each component of the error decays exponentially, at the rate of its eigenvalue. The model fits the directions the kernel resolves, at rates the kernel sets, and it cannot fit what the kernel does not see. The closed form below writes the whole trajectory from two quantities computed before training starts: the kernel and the output at initialization.

## The smallest model that shows it

The smallest network in which both the output and the feature map move is a two-layer network with $m$ hidden units and both layers trained. Its output is a sum of $m$ terms, one per hidden unit, and its gradient at initialization has an entry for the output weight of each unit and an entry for each coordinate of the weight vector of each unit. The linearized network keeps those features per unit fixed and is therefore a linear model in the gradients at initialization. It is trained as a [[Random features model|random features]] model whose features are the gradients of the network at initialization, which is how [[lee2019wide]] describe the linearized dynamics (Section 2.4).

This is also the model that makes the closed form concrete. On the training inputs the tangent kernel at initialization is the Gram matrix of those features, and the trajectory is the one the next section states; the [[Neural tangent kernel]] page computes the features and the kernel of this network explicitly. For a single hidden unit the model has one feature for the output weight and one for each coordinate of the weight vector, and the closed form can be checked by hand.

The same model shows what the linearization is not. It is affine in the parameters but not linear in the inputs: the input enters through the network output and through the gradient at initialization, and with a non-linear activation both are non-linear functions of the input. A [[Deep linear network (definition)|deep linear network]], by contrast, has no non-linearity at all and is linear in its inputs, but not in its parameters; the linearization of a network is a different object (Section 1.1 of [[lee2019wide]]).

## Formal statement

The model itself is a definition: replace the network by its first-order expansion at initialization.

![[Linearized network (definition)]]

On the squared loss its training has an explicit solution, a matrix exponential in the tangent kernel at initialization.

![[Gradient flow on a linearized network with the squared loss has a closed form]]

The reason the model is more than a formal device is that a wide network stays close to it. The next result is the theorem of [[lee2019wide]]: the discrepancy between the trained network and its linearization, the parameter displacement scaled by the square root of the width, and the drift of the kernel all vanish as the common width grows, uniformly in time, provided the learning rate is below a threshold set by the extreme eigenvalues of the limiting kernel.

![[A trained network stays within O(m to the minus one half of its linearization as the width grows)]]

In the infinite-width limit the linearized network and the trained network follow the same trajectory: the theorem makes the difference vanish, and the closed form then gives the trajectory itself.

## Evidence and limits

The theorem is asymptotic in the width. At finite width the agreement between a network and its linearization is an empirical observation, and [[lee2019wide]] report it across architectures, optimizers and losses. The discrepancy falls as the width grows and grows with the size of the dataset, so a finite network is closer to its linearization when it is wide for the data it is trained on.

![[Finite-width networks follow the dynamics of their linearization]]

The linearized model is a kernel method, and the limits of kernel methods are its limits. A one-neuron target is the smallest example: for inputs uniform on the sphere and noiseless labels, a network trained by gradient descent learns it from $n \ge C\,d\log d$ samples with error of order $(d\log d)/n$, while every rotationally invariant kernel method has an error bounded away from zero when the sample size lies between consecutive powers of the dimension. The tangent kernel of an infinitely wide fully connected network with a Gaussian initialization is rotationally invariant (Section 1.4 of [[ghorbani2021linearized]]), so the linearized network of such a network is a kernel method with a rotationally invariant kernel.

![[A single-neuron target that a linearized network cannot learn without many samples]]

The degradation is visible in practice as well. When the output of a convolutional network is scaled until training is lazy, so that the trained model is described by its linearization, the test accuracy on CIFAR-10 falls far below that of the same architecture trained at the ordinary scale ([[chizat2019lazy]]).

![[Lazy training degrades the accuracy of convolutional networks]]

What the results do not say is how much of a real training run is described by the linearization. [[lee2019wide]] report that the agreement is good for the architectures and datasets they tried and, citing Novak et al., note that the comparison between finite- and infinite-width networks depends on the architecture; they call the factors behind those performance gaps an open question (Section 4).

## Relation to other ideas

The [[Neural tangent kernel]] is the kernel of the linearized model. At finite width it is the empirical kernel at initialization and the linearized network is a kernel method with that kernel; in the infinite-width limit it becomes a deterministic kernel, which is the kernel of the closed form.

[[Lazy training]] is the regime that produces the linearization by scaling rather than by width. [[chizat2019lazy]] measure how far the feature map moves relative to how far the loss falls, and show that a large output scale, or a large initialization variance for a homogeneous model, makes that ratio small and the trained model close to its linearization, provided the initial output stays bounded. Both routes describe the same object, the first-order expansion at initialization. The other end of the spectrum, in which the features move and the model learns them, is the subject of [[Lazy and rich regimes]].

[[Finite-width corrections]] are the corrections to the infinite-width picture that this page states: the theorem above bounds the leading discrepancy by a power of the width, and the empirical result reports how it grows with the dataset. The linearized network is also a [[Random features model]], the model in which the first layer is random and frozen; the difference is that here the frozen features are the gradients of a network at initialization rather than the activations of a random layer.

The linearized model is a kernel method, and what it can represent is fixed by its kernel. The [[Deep linear network (definition)|deep linear network]] is a different model with a confusingly similar name: it is linear in its inputs, while a linearized network is affine in its parameters, linear in their change from the initialization. Which of the two regimes a practical run is in, and how the linearization breaks down as the learning rate or the initialization scale grows, is discussed in [[Lazy and rich regimes]].