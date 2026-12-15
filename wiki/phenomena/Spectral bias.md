---
type: phenomenon
aliases: [Frequency principle, F-Principle]
summary: "Low-frequency components of the target are learned before high-frequency ones."
home:
  - "[[Phenomena]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Frequency of a function]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: []
status: partial
review: draft
---

> [!claim]
> During gradient-based training, networks fit the low-frequency components of a target before the high-frequency ones, so the order of fitting is a bias of the training procedure and not only of the model class ([[xu2020frequency]]; [[rahaman2019spectral]]).

**Spectral bias** is the observation that a network trained by gradient descent fits the low-frequency components of its target before the high-frequency components. [[rahaman2019spectral]] named it and demonstrated it for ReLU networks; [[xu2020frequency]] independently called the same behaviour the *frequency principle*. The order matters because it is a form of implicit bias: among the functions that fit the data, training reaches the smoother ones first ([[xu2020frequency]]). [[xu2020frequency]] uses it to explain good generalization when the target's power is concentrated at low frequencies, and poor generalization on a parity function whose power is concentrated at high frequencies.

```widget
id: spectral-bias-kernel-flow
caption: A target on the circle that is the sum of three sine waves, of frequencies 2, 6 and 14, and the function of an infinitely wide [[two-layer ReLU network in the lazy regime]] at a chosen training time. Each frequency is learned at the rate of its eigenvalue of the [[neural tangent kernel]] ([[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]]). The three frequencies are even, and their eigenvalues, which the figure computes from the kernel, fall as the frequency rises, in line with what [[Lower-degree spherical harmonics have larger neural tangent kernel eigenvalues on the unit sphere]] says of the even degrees. So the slow wave is fitted long before the fast one. The curve is the closed form of kernel gradient flow with the limiting kernel; no network of finite width is trained.
```

## The phenomenon

Two independent lines of experiments report the same order. On synthetic one-dimensional targets that are sums of sinusoids, the Fourier amplitude at the lower frequencies rises first even when the higher frequencies have larger amplitudes; on MNIST with low- and high-frequency noise added to the target, the validation loss is harmed by low-frequency noise and hardly by high-frequency noise ([[rahaman2019spectral]]). On MNIST and CIFAR-10, the low-frequency part of the target converges before the high-frequency part in both a projection measurement and a filtering measurement. The projection measurement uses a fully connected tanh network and a small ReLU convolutional network with cross-entropy loss; the filtering measurement adds VGG16 and an MSE-trained fully connected network ([[xu2020frequency]]).

![[Low frequencies are learned before high frequencies in feedforward networks]]

![[The frequency principle holds on image classification tasks]]

The two papers measure frequency differently. [[rahaman2019spectral]] takes the Fourier transform of the network function on a grid; [[xu2020frequency]] takes the response frequency of the input-output map through a non-uniform discrete Fourier transform. [[Frequency of a function]] fixes the sense used here. Both papers measure the fit at individual frequencies during training (Rahaman the normalized Fourier amplitude, Xu the relative error), so the finding concerns the order of fitting and not only the final function.

## The smallest model that shows it

A setting in which the order can be calculated is a [[two-layer ReLU network in the lazy regime]] with [[inputs uniform on the unit sphere]]. There the training dynamics are a linear system, its eigenvectors are spherical harmonics, and the error along each eigenvector decays at a rate set by the corresponding eigenvalue ([[basri2019convergence]]; [[cao2021understanding]]). The lower-degree harmonics have the larger eigenvalues, so they are learned first.

![[In the lazy regime, gradient descent learns each neural tangent kernel eigenfunction at a rate set by its eigenvalue]]

![[Lower-degree spherical harmonics have larger neural tangent kernel eigenvalues on the unit sphere]]

Combining the eigenvalue order with the linear dynamics gives a quantitative prediction for the time to learn a pure frequency. On the circle the predicted time grows as the square of the frequency, on the two-sphere as the cube, and in higher dimensions as a larger power; experiments with shallow and deep networks follow these powers ([[basri2019convergence]]).

![[Convergence time of a two-layer network grows with the frequency of the target]]

Two features of this model are worth separating. The order follows from the eigenvalues of the kernel and, in the bound of [[cao2021understanding]], holds for arbitrary labels; it does not require the target to be low-frequency. And the model assumes the lazy regime, in which the network does not move far from its initialization. What changes outside that regime is the subject of the rest of the page.

## Explanations

In the lazy regime the explanation is the eigenvalue order of the neural tangent kernel: components along directions with larger eigenvalues decay faster ([[cao2021understanding]]; [[basri2019convergence]]). The eigenvalue order for the sphere is the content of the previous section. The same mechanism is used for coordinate MLPs. A standard MLP's neural tangent kernel has a rapidly decaying spectrum, so high-frequency components converge slowly; a Fourier feature mapping makes the composed kernel stationary and its bandwidth tunable, which lets the network fit high frequencies ([[tancik2020fourier]]).

![[A Fourier feature mapping makes the composed neural tangent kernel stationary]]

A second explanation is internal to the network rather than to a fixed kernel. The Fourier transform of a ReLU network decays as a power of the frequency, and the numerator of that transform is bounded by the number of linear regions times the Lipschitz constant. The authors argue that the bound on the Lipschitz constant of the network grows with the parameter norm, which gradient descent increases only gradually during training, so higher frequencies become expressible late in training; the argument assumes that the Lipschitz constant of the target is larger than that of the network at initialization ([[rahaman2019spectral]]).

![[The Fourier spectrum of a ReLU network decays as a power of the frequency]]

A third explanation works from the activation function. For a one-hidden-layer tanh network initialized near zero, the gradient of the loss at a lower frequency dominates the gradient at a higher frequency except on an exponentially small set of parameters, so, when the target has only these two frequencies, the lower-frequency loss decreases faster ([[xu2020frequency]]).

![[Near zero initialization, lower-frequency gradients dominate in a tanh network]]

Each explanation is a statement about its own model. The kernel calculation is in the lazy regime; the ReLU spectrum is a bound on the network's Fourier transform, which the authors connect to training by an argument about the growth of the weights; the tanh calculation is at a small initialization. The theorems are stated for those models, and the sources present the deep-network evidence as experimental ([[cao2021understanding]]; [[rahaman2019spectral]]; [[xu2020frequency]]).

## How robust is it?

The order is not confined to one architecture or one loss. [[xu2020frequency]] find it with tanh and ReLU networks, fully connected and convolutional networks, VGG16, mean squared error and cross-entropy. [[basri2019convergence]] find the predicted power laws in two-layer networks, a five-hidden-layer network and a ten-hidden-layer residual network, on data from single harmonics on a sphere embedded in higher dimension.

The shape of the data manifold changes the ease of learning high frequencies. On a flower-shaped curve, more petals make a high-frequency signal along the curve easier to learn ([[rahaman2019spectral]]).

![[High frequencies are easier to learn on complex data manifolds]]

Two limits are known. A two-layer ReLU network without a bias term has no coefficient at any odd frequency above one; adding a bias removes the null space ([[basri2019convergence]]).

![[A bias-free two-layer ReLU network cannot represent odd frequencies above one]]

The order can also be changed by changing the kernel. A Fourier feature mapping widens the composed neural tangent kernel and lets a coordinate MLP fit high frequencies; across image, shape, CT, MRI and inverse-rendering tasks, it improves the results ([[tancik2020fourier]]).

![[Fourier features overcome spectral bias in coordinate MLPs]]

On non-uniform input distributions the theory no longer gives the eigenfunctions exactly, but [[cao2021understanding]] report that lower-degree components are still learned relatively faster in experiments on piecewise-uniform, anisotropic Gaussian and Gaussian-mixture inputs.

## What is not understood

The kernel theorems above stop at the lazy regime ([[cao2021understanding]]; [[basri2019convergence]]); the tanh theorem is at a small initialization ([[xu2020frequency]]), and the ReLU spectrum bound holds for general networks ([[rahaman2019spectral]]). [[cao2021understanding]] state that a characterization beyond the neural tangent kernel regime is future work, and [[basri2019convergence]] leave open how far their linear predictions reach in large-scale systems. The experiments on deep networks show the order and the predicted power laws, but the theories that explain them are proved under the restrictions just listed, not for the experiments themselves.

The manifold experiment shows that the shape of the data changes which frequencies a network can express for a given signal, and its account of that is a stationary-phase approximation rather than a theorem ([[rahaman2019spectral]]). For coordinate MLPs the practical consequence is that an input mapping changes the kernel spectrum, and the scale of the mapping trades convergence against overfitting ([[tancik2020fourier]]).