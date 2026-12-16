---
type: result
summary: On CIFAR-10, the ranking of examples by forgetting count stabilizes after about 75 epochs, and the unforgettable examples of a small network largely agree with the ResNet18's.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 6, Figure 7"
about: ["[[Example difficulty]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[A convolutional classifier with two convolutional layers and one fully connected layer, on MNIST or permuted MNIST]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]", "[[A two-convolutional-layer classifier trained by stochastic gradient descent with momentum and dropout]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

The order of the training examples of [[CIFAR-10]] by [[Forgetting count|forgetting count]] is much the same whatever network computes it and whatever point in the run it is read at. The Spearman rank correlation between the ordering at the end of a 200-epoch ResNet18 run and the ordering after fewer epochs is high from about 75 epochs on, and 25 epochs already give a good correlation, the unforgettable examples being retrieved with high precision and recall after 50 epochs. A simpler network — two convolutional layers followed by two fully connected ones — produces an ordering whose unforgettable examples largely agree, in a precision-recall sense, with those of the ResNet18; and a WideResNet-28-10 trained on CIFAR-10 pruned by the ResNet18's ordering still performs near optimally with 30% of the dataset removed, so the ordering transfers to an architecture it was not computed on.

```quote
As seen in Fig. 7 (Left), the ordering is very stable after $75$ epochs, and we found a reasonable number of epochs to get a good correlation to be 25 [...] We see a reasonably strong agreement between the unforgettable examples of the convolutional neural network and the ones of the ResNet18. [...] the network still performs near optimally with $30\%$ of the dataset removed.
```

## Method

The base run is the ResNet18 with cutout of the source's CIFAR-10 setup, 200 epochs, cross-entropy loss, stochastic gradient descent with Nesterov momentum — the 200 epochs the source states for its CIFAR-10 runs (lines 189, 678). The ordering at each earlier epoch is compared with the final one by Spearman correlation, and the unforgettable examples of the two architectures by precision and recall. The WideResNet-28-10 is trained with Adam at learning rate $0.001$ on the subset the ResNet18 ordering selects, and its test error against the fraction removed is compared with the random-subset curve.

## Remarks

- The transfer is measured on one dataset and between the four architectures of the source; it says that the ordering is a property of the data and the task to the accuracy these measurements reach, not that any ordering works for any model.
- The source motivates the transfer by cost: estimating the forgetting statistics of the WideResNet through the ResNet18 saves about six hours of training on one GPU.
