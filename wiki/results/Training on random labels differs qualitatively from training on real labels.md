---
type: result
summary: Training on real data and on randomly labelled data leads to qualitatively different behaviour in how examples are fitted and how sensitive the loss is to each example.
rigor: empirical
provenance: published
source: "[[arpit2017closer]]"
locator: "Sections 3.1 and 3.2"
about: ["[[Memorization of random labels]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

Real data and random data are not fitted in the same way.

- **Example difficulty.** On real data, some training examples are consistently classified correctly or incorrectly after a single epoch from many random initializations; on random data the differences between examples are much smaller. For random inputs, the variation in per-example difficulty is consistent with binomial noise; for random labels it is not.
- **Loss sensitivity.** Measure the norm of the gradient of the loss at a later step with respect to an earlier training example. On real data this sensitivity is concentrated on a few examples, while on random data it is high for almost every example.
- **Unique classes.** When every training example is given its own class, so that the network has to learn to identify each example uniquely, it still behaves differently on real inputs than on random inputs.

```quote
We find that, for real data, many examples are consistently classified (in)correctly after a single epoch, suggesting that different examples are significantly easier or harder in this sense. [...] For noise data, the difference between examples is much less, indicating that these examples are fit (more) independently. [...] For randX, apparent differences in difficulty are well modeled as random Binomial noise. For randY, this is not the case, indicating some use of shared patterns. [...] We find that for real data, only a subset of the training set has high $\bar{g}_{\mathbf{x}}$, while for random data, $\bar{g}_{\mathbf{x}}$ is high for virtually all examples. We also find a different behavior when each example is given a unique class; in this scenario, the network has to learn to identify each example uniquely, yet still behaves differently when given real data than when given random data as input.
```

## Method

The experiments use two-layer multilayer perceptrons with 4096 hidden units on MNIST and small AlexNet-style convolutional networks on CIFAR-10. The multilayer perceptrons are trained for 1000 epochs with stochastic gradient descent and learning rate $0.01$. The convolutional networks use stochastic gradient descent with momentum $0.9$ and learning rate $0.01$, halved every 15 epochs.

For the example-difficulty experiment, a two-layer multilayer perceptron is trained for one epoch from 100 different random initializations and shufflings of the data, and the average misclassification rate of each example is recorded. The loss sensitivity of an example $x$ is the $\ell_1$ norm of the gradient of the loss after $t$ updates with respect to $x$, averaged over $t$ up to $T$; it is computed by unrolling the stochastic gradient steps. The spread of this quantity over the training set is summarized by its Gini coefficient. The unique-class experiment gives each of 1000 downscaled $14 \times 14$ MNIST images its own class and trains a fully connected network with 2 layers of 16 units on it.

> [!notation]
> - $T$ — the number of training steps over which the loss sensitivity is averaged.

## Remarks

- The paper does not give *memorization* a formal definition; it takes the word for the behavior exhibited by networks trained on noise, where the noise is random inputs (`randX`) or random labels (`randY`).
- These differences are what the paper uses to argue that networks do not fit real data by the same brute-force process that fits random labels. [[Networks learn simple patterns before fitting random labels]] states the learning-order result that makes the same point.