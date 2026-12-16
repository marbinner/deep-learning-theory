---
type: result
summary: Removing CIFAR-10 training examples in order of increasing forgetting count keeps test error, 30% removed with comparable performance, where removing a random subset of the same size drops it rapidly.
rigor: empirical
provenance: published
source: "[[toneva2019empirical]]"
locator: "Section 5, Figures 5 and 6"
about: ["[[Example difficulty]]"]
assumes: ["[[MNIST]]", "[[Permuted MNIST]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[A convolutional classifier with two convolutional layers and one fully connected layer, on MNIST or permuted MNIST]]", "[[A ResNet18 with cutout on CIFAR-10 or CIFAR-100]]", "[[A two-convolutional-layer classifier trained by stochastic gradient descent with momentum and dropout]]", "[[A ResNet18 classifier trained by stochastic gradient descent with Nesterov momentum and a divided learning rate]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

The forgetting order of a run says which training examples a retrained model can do without. On [[CIFAR-10]], retraining a ResNet18 from scratch on subsets selected by increasing [[Forgetting count|forgetting count]] keeps the test error of the full-dataset model when 30% of the training set is removed, with degradation below 0.2% at 35%, while removing a random subset of the same size drops performance rapidly; the vertical line at which every unforgettable example has been removed falls well inside the flat part of the curve. The same holds on the other datasets at larger fractions: up to 50% of permuted MNIST and 80% of MNIST can be removed without hurting the final generalization. Removing contiguous chunks of 5,000 increasingly forgotten examples costs more than removing random ones over most of the curve, and the cost rises again at the most forgotten end, which the source reads as outliers and mislabeled examples hurting performance.

```quote
We observe that when removing a random subset of the dataset, performance rapidly decreases. Comparatively, by removing examples ordered by number of forgetting events, $30\%$ of the dataset can be removed while maintaining comparable generalization performance as the base model trained on the full dataset, and up to $35\%$ can be removed with marginal degradation (less than $0.2\%$). The results on the other datasets are similar: a large fraction of training examples can be ignored without hurting the final generalization performance of the classifiers
```

## Method

Each point of the pruning curve is a full retraining from scratch, with the hyperparameters of the base model: the ResNet18 with cutout on CIFAR-10, the two-convolutional-layer network with stochastic gradient descent and momentum on MNIST and permuted MNIST, cross-entropy loss, and the subsets are the examples with the smallest forgetting counts, the counts computed from a first full run of the same setup over five seeds. Random removal draws the subset uniformly at random. The chunks experiment removes 5,000 examples at a time, in order of increasing average forgetting count, from the full dataset.

## Remarks

- The source reads the result as evidence that the forgettable examples play the part of support vectors in the maximum-margin picture of [[soudry2018implicit]]: the examples that shape the decision boundary are the ones that are forgotten during training. The paper offers this as an interpretation; it proves nothing about the boundary.
- The right end of the chunk curve rising means the most forgotten examples can be actively harmful, which the source connects to the noisy-label experiment ([[Noisy labels concentrate the forgetting]]).
- Pruning by this order is one of the data-pruning strategies the later literature compares; [[sorscher2022beyond]] benchmark ten supervised pruning metrics on ImageNet — influence scores, EL2N, DDD, memorization, ensemble active learning, forgetting, and two prototypicality metrics — with forgetting one of them (Section 5, Figure A).
