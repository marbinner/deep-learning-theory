---
type: result
summary: At extreme sparsity, subnetworks found by iterative magnitude pruning reach full accuracy when they are stable to SGD noise.
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Sections 4.1 to 4.3"
uses: ["[[Iterative magnitude pruning]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Across LeNet on MNIST, ResNet-20 and VGG-16 on CIFAR-10, and ResNet-50 and Inception-v3 on ImageNet, at the most extreme sparsity for which [[Iterative magnitude pruning|iterative magnitude pruning]] returns a matching subnetwork, the subnetwork reaches the accuracy of the full network when it is stable to SGD noise, and where it is unstable it is not matching. The source states the correspondence one way, that the sparsest subnetworks only train to full accuracy when they are stable; in these experiments it also reports no subnetwork that is stable and not matching, and says that the rewinding points at which the subnetworks become matching closely coincide with those at which they become stable. Stability is measured by the error barrier along the linear path between two runs from the same weights with different SGD noise. The iterative magnitude pruning subnetworks of LeNet, and of ResNet-20 and VGG-16 at a lower learning rate or with warmup, are stable and matching when rewound to initialization. Those of standard ResNet-20, VGG-16, ResNet-50 and Inception-v3 are neither stable nor matching when rewound to initialization, and are no more accurate than randomly pruned or reinitialized subnetworks.

```quote
We find that instability analysis offers new insights into the behavior of IMP subnetworks and a potential explanation for their successes and failures. Namely, the sparsest IMP subnetworks only train to full accuracy when they are stable to SGD noise. [...] When we perform instability analysis on these subnetworks, we find that they are only matching when they are stable to SGD noise (Figure 5). The IMP subnetworks of LeNet, ResNet-20 (low, warmup), and VGG-16 (low, warmup) are stable and matching (Figure 5, left). In all other cases, IMP subnetworks are neither stable nor matching (Figure 5, left). [...] In summary, at these extreme sparsities, IMP subnetworks are matching when they are stable.
```

## Method

For each network, the source trains two copies from the same weights with different data orders and augmentations, linearly interpolates between the resulting weights, and measures the maximum increase in error along the path. The source defines a network as stable to SGD noise when the two copies are linearly mode connected, that is when the instability — this maximum increase in error — is approximately zero; empirically it takes instability below 2% to be stable, a margin it says accounts for noise. A subnetwork is matching when its accuracy drop from the full network is below 0.2 percentage points; the source counts a rewinding point as matching only where a majority of its runs are matching. The sparsity levels are the most extreme levels for which iterative magnitude pruning returns a matching subnetwork at any rewinding step. The networks and hyperparameters are those in the source's Table 1.

## Remarks

The result is empirical: it reports that stability and accuracy coincide in these experiments, not that stability causes accuracy. It does not show that a sparse subnetwork found at initialization trains in isolation in the larger settings.
