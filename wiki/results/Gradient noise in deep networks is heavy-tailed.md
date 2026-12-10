---
type: result
summary: In the fully connected and convolutional networks tested, the stochastic gradient noise has an estimated tail index far below two, so it is far from Gaussian and, if stable, has infinite variance.
rigor: empirical
provenance: published
source: "[[simsekli2019tail]]"
locator: "Section 4, Effect of varying network size"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[MNIST]]", "[[Cross-entropy loss]]", "[[Linear hinge loss]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["initialization"]
shows: ["[[Heavy-tailed distribution]]"]
quantity: ["[[Tail index]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Heavy-tailed gradient noise]]"]
review: draft
---

For [[Multilayer perceptron|fully connected networks]] of two to ten layers with widths from 2 to 1024, trained on MNIST and [[CIFAR-10]], and for AlexNet on [[CIFAR-10]] and [[CIFAR-100]], trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[cross-entropy loss]] or a linear hinge loss, the stochastic gradient noise, the difference between the minibatch gradient and the full gradient, has an estimated tail index far below two. On CIFAR-10 the estimate lies between 1.1 and 1.2 for the fully connected networks and between 1.0 and 1.1 for the trained convolutional networks, and on MNIST it falls as the network grows; the authors report that in all configurations the noise is far from Gaussian.

```quote
In all our configurations, the stochastic gradient noise turns out to be highly non-Gaussian and possesses a heavy-tailed behavior. [...] The first striking observation is that in all the cases, the estimated tail-index is far from $2$ with a very high confidence (the variance of the estimates were around $0.001$), meaning that the distribution of the gradient noise is highly non-Gaussian.
```

## Method

The noise is measured at the parameters of a training run: at every hundredth step the full gradient on the training set is computed, the data are split into disjoint minibatches of the chosen size, and each minibatch gradient is subtracted from the full gradient. The resulting vectors are concatenated and their tail index is estimated with the estimator of Mohammadi et al. (2015) for symmetric stable distributions, which is consistent when the noise is stable and does not require the scale. Training uses SGD without momentum or weight decay, on MNIST and CIFAR-10 with the fully connected networks and on CIFAR-10 and CIFAR-100 with AlexNet, with the cross-entropy and the linear hinge loss and three seeds, until the training accuracy reaches one or an iteration limit is hit; the minibatch size is 500 and the learning rate 0.1 unless the experiment varies them. The architectures and the datasets that the page lists are the setups that were tried; the paper names no initialization and reports three random seeds.

## Remarks

- The estimate is a tail index under the assumption that the noise is stable; the paper does not test that assumption against a Gaussian alternative. [[panigrahi2019non]] reports Gaussian noise for large minibatches and objects that the estimator is applied where the noise need not be stable and its coordinates need not be independent.
- A tail index below two means that the second moment of the noise is infinite, so the variance that a Langevin approximation would need does not exist; this is stated in [[simsekli2019tail]] with the properties of stable distributions.
