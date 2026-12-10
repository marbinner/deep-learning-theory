---
type: result
summary: In the networks tested, the stochastic gradient noise looks Gaussian to two tests for batch size 4096 throughout training and for batch size 256 at the start of training, and not for batch size 32.
rigor: empirical
provenance: published
source: "[[panigrahi2019non]]"
locator: "Section 3.2, Observations and Conclusion"
assumes: ["[[CIFAR-10]]", "[[MNIST]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Uniform Xavier initialization]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Heavy-tailed gradient noise]]"]
contradicts: ["[[The tail index of gradient noise does not rise with the minibatch size]]"]
review: draft
---

For a three-layer [[Multilayer perceptron|fully connected network]], AlexNet, ResNet18 and VGG16, with and without batch normalization, on [[CIFAR-10]] and MNIST, trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[cross-entropy loss]], constant learning rates of $10^{-1}$, $10^{-2}$ and $10^{-3}$ and batch sizes 32, 256 and 4096, the projections of the stochastic gradient noise onto 1000 random directions give a high average confidence under the Shapiro-Wilk test and a large fraction of directions accepted by the Anderson-Darling test in the following cases: for batch size 4096 throughout training, and for batch size 256 at the beginning of training, after which it becomes non-Gaussian. At batch size 32 the noise does not look Gaussian at any point in training. The authors report this as the distribution being best described as Gaussian for batch sizes of 256 and above at least in the early phases of training.

```quote
We see that SGN looks Gaussian to statistical tests in Fig 2(a) for Resnet18 throughout the training for batch-size $4096$. In contrast, in Fig. 2(c) the behavior is not Gaussian anywhere for batch-size $32$. For intermediate batch-sizes such as $256$, behavior was Gaussian at the beginning of the training, and later becomes non-Gaussian. We observe this behavior consistently across different architectures, data-sets, and larger batch-sizes.
```

## Method

At multiples of 100 iterations the noise is sampled with 1000 minibatches drawn with replacement at the training batch size, each noise vector is projected onto 1000 random unit directions, and the two tests are applied to the projections; the average confidence and the fraction of directions accepted are compared with the same tests on Gaussian samples. The models are trained with constant learning rate minibatch SGD, and the tests run on a three-layer fully connected network, AlexNet, ResNet18 and VGG16 on CIFAR-10 and MNIST. The source says that all layers were initialized with Xavier initialization, which the page records as [[Uniform Xavier initialization]]; it names no other initialization.

## Remarks

- The paper tests a Gaussian hypothesis; it does not estimate a tail index. A distribution with heavy tails can pass a Gaussianity test on a finite sample, and the authors present the outcome as the best description of the noise rather than as a bound on a tail index.
- The authors argue that the tail-index estimate of [[simsekli2019tail]] rests on two assumptions that the noise need not meet: that it is stable, which the estimator assumes, and that its coordinates are independent and identically distributed, which over-parameterized networks need not satisfy.
- The learning rates are those of the source's experiments; the statement is an observation of the settings that were tried.
