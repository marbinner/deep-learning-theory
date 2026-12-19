---
type: assumption
summary: A classifier of two convolutional layers and one fully connected layer with ReLU units, trained on MNIST or permuted MNIST by stochastic gradient descent with momentum 0.5, learning rate 0.01 and dropout.
axis: algorithm
source: "[[toneva2019empirical]]"
locator: "Section 3.1, Appendix 9"
review: draft
---

The network is two convolutional layers (5 by 5 filters, 10 then 20 feature maps) and one fully connected layer of 50 hidden units, with ReLU units and a softmax output, trained to minimize the [[Cross-entropy loss|cross-entropy loss]] by [[Stochastic gradient descent with momentum|stochastic gradient descent]] with learning rate $0.01$ and momentum $0.5$, with dropout. The source uses it on [[MNIST]], reaching 0.8% test error, and on [[Permuted MNIST]]. The source states no epoch count for these runs; the 200 epochs it gives (lines 189, 678) are those of its CIFAR-10 ResNet18 runs.

```quote
The MNIST networks are trained to minimize the cross-entropy loss using stochastic gradient descent with a learning rate of $0.01$ and a momentum of $0.5$.
```

## Remarks

- The source states no epoch count for these MNIST runs; the 200 epochs it gives elsewhere (lines 189, 678) are those of its CIFAR-10 ResNet18 runs, and the Section 6 comparison also reads the ordering at 25, 50 and 75 epochs ([[Forgetting orderings transfer across architectures and epochs]]).
- The architecture has 50 hidden units in its fully connected layer and no residual connections. It is not the "simpler convolutional neural network" of Section 6: that one has 6 then 16 feature maps, a max pooling layer and fully connected layers of 120 and 84 units, and the source specifies it separately in its Appendix 9 ([[The Section 6 convolutional classifier with two convolutional and two fully connected layers, on CIFAR-10]]); this network takes no part in any transfer measurement.
- The CIFAR-10 runs use the ResNet18 rule of [[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]].
