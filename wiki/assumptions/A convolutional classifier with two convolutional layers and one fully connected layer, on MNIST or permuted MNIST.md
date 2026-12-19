---
type: assumption
summary: A classifier of two convolutional layers and one fully connected layer with ReLU units, trained to minimize the cross-entropy loss on MNIST or permuted MNIST.
axis: architecture
source: "[[toneva2019empirical]]"
locator: "Section 3.1, Appendix 9"
review: draft
---

The network is two convolutional layers (5 by 5 filters, 10 then 20 feature maps) and one fully connected layer of 50 hidden units, with ReLU units and a softmax output, trained to minimize the [[Cross-entropy loss|cross-entropy loss]] on [[MNIST]] or [[Permuted MNIST]].

```quote
The MNIST networks are trained to minimize the cross-entropy loss using stochastic gradient descent with a learning rate of $0.01$ and a momentum of $0.5$.
```

## Remarks

- The training rule, the learning rate and the momentum are recorded in [[A two-convolutional-layer classifier trained by stochastic gradient descent with momentum and dropout]]; this note names the function class, that one the optimizer.
- The architecture has 50 hidden units in its fully connected layer and no residual connections. It is not the "simpler convolutional neural network" of Section 6: that one has 6 then 16 feature maps, a max pooling layer and fully connected layers of 120 and 84 units, and the source specifies it separately in its Appendix 9 ([[The Section 6 convolutional classifier with two convolutional and two fully connected layers, on CIFAR-10]]); this network takes no part in any transfer measurement.
- The CIFAR-10 and CIFAR-100 runs use the ResNet18 of [[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]].