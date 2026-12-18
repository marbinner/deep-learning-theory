---
type: result
summary: For full-batch gradient descent on a fully connected tanh network trained on a subset of CIFAR-10 at a step size small enough to stay stable, the sharpness rises throughout training.
rigor: empirical
provenance: published
source: "[[cohen2021gradient]]"
locator: "Sections 3.1 and 4"
assumes: ["[[CIFAR-10]]", "[[Squared loss]]", "[[Gradient descent (definition)]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]", "[[Transformers]]"]
unreported: [initialization, regime]
about: ["[[Progressive sharpening]]", "[[Mechanism of the edge of stability]]"]
shows: ["[[Progressive sharpening]]"]
review: draft
---

Run full-batch [[Gradient descent (definition)|gradient descent]] with a fixed step size $\eta$ on the training objective of a neural network, and let $H=\nabla_\theta^2\mathcal{L}(\theta)$ be its Hessian. The paper reports that so long as the sharpness $\lambda_{\max}(H)$ is below $2/\eta$, the sharpness tends to increase throughout training; gradient flow, the limit of gradient descent as $\eta$ tends to $0$, has the same tendency. Brief decreases, especially at the beginning of training, are followed by a return to continual increase.

```quote
When training neural networks, it seems to be a general rule that so long as the sharpness is small enough for gradient descent to be stable ($<2/\eta$, for vanilla gradient descent), gradient descent has an overwhelming tendency to continually increase the sharpness. [...] We call this phenomenon progressive sharpening. By “overwhelming tendency,” we mean that gradient descent can occasionally decrease the sharpness (especially at the beginning of training), but these brief decreases always seem be followed by a return to continual increase.
```

The paper illustrates the tendency on a fully connected network with two hidden layers of width 200 and tanh activations, trained on a subset of 5,000 examples from CIFAR-10 with mean squared error loss at the small step size $\eta=2/600$, stopped at 99% training accuracy: the sharpness rises continually, apart from a brief dip at the beginning. The paper reports progressive sharpening across eleven fully connected and convolutional architectures on the same subset — with cross-entropy loss the rise ends in the drop of the sharpness at the end of training — and on standard architectures on the full CIFAR-10 training set, on a transformer on WikiText-2, on deep linear networks on Gaussian data, and on a synthetic regression task.

## Method

The paper computes the sharpness as the largest eigenvalue of the Hessian of the training loss, over the training set or over a subset of it. It runs full-batch gradient descent at fixed step sizes and, to separate the rise of the sharpness from the instability of a finite step size, it also integrates the gradient flow equation by Runge-Kutta. On a VGG with batch normalization trained by gradient flow on the full CIFAR-10 training set, the sharpness rises from 6.3 at initialization to a peak of 2227.6; for a VGG without batch normalization it rises from 0.64 to 2461.78, and for a ResNet from 1.07 to 760.6, by the point where training stops (37.1% and 43.2% training accuracy).

## Remarks

- The paper states the tendency as a rule with exceptions in degree, not a theorem: it writes that it does not know why progressive sharpening occurs.
- With cross-entropy loss the sharpness typically drops at the end of training, while the largest eigenvalue of the neural tangent kernel still rises; the paper explains the drop by the second derivative of the cross-entropy loss becoming small as the margins grow.
- The rise is to a lesser degree for wider networks, for shallower networks and for easier or smaller datasets, and vanishes in the infinite-width limit under the NTK parameterization.
- The paper reports the tendency for full-batch gradient descent and gradient flow. Under stochastic gradient descent the sharpness does not settle at a fixed value in the same way.
- On [[Mechanism of the edge of stability]]: this is the first half of that problem's mechanism as an empirical fact in one architecture — full-batch gradient descent on the tanh network raises the sharpness throughout training while it is below $2/\eta$ — and it is what the problem asks a proof to establish from checkable conditions rather than to measure.