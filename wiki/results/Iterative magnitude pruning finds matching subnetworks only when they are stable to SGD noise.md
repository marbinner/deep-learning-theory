---
type: result
summary: At extreme sparsity, subnetworks found by iterative magnitude pruning reach full accuracy exactly when they are stable to SGD noise.
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Sections 4.1 to 4.3"
uses: ["[[Iterative magnitude pruning]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Across LeNet on MNIST, ResNet-20 and VGG-16 on CIFAR-10, and ResNet-50 and Inception-v3 on ImageNet, at the most extreme sparsity for which [[Iterative magnitude pruning|iterative magnitude pruning]] returns a matching subnetwork, the subnetwork reaches the accuracy of the full network exactly when it is stable to SGD noise. Stability is measured by the error barrier along the linear path between two runs from the same weights with different SGD noise. The iterative magnitude pruning subnetworks of LeNet, and of ResNet-20 and VGG-16 at a lower learning rate or with warmup, are stable and matching when rewound to initialization. Those of standard ResNet-20, VGG-16, ResNet-50 and Inception-v3 are neither stable nor matching when rewound to initialization, and are no more accurate than randomly pruned or reinitialized subnetworks.

## Method

For each network, the source trains two copies from the same weights with different data orders and augmentations, linearly interpolates between the resulting weights, and measures the maximum increase in error along the path. A subnetwork is stable when this instability is below 2%. A subnetwork is matching when its accuracy drop from the full network is below 0.2 percentage points. The sparsity levels are the most extreme levels for which iterative magnitude pruning returns a matching subnetwork at any rewinding step. The networks and hyperparameters are those in the source's Table 1.

## Remarks

The result is empirical: it reports that stability and accuracy coincide in these experiments, not that stability causes accuracy. It does not show that a sparse subnetwork found at initialization trains in isolation in the larger settings.
