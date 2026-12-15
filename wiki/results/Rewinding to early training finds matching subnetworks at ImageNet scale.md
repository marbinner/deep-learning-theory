---
type: result
summary: Rewinding the surviving weights to an early training step rather than to initialization makes iterative magnitude pruning find matching subnetworks for ResNet-50 and Inception-v3 on ImageNet.
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Sections 4.3, 4.4 and 5"
uses: ["[[Iterative magnitude pruning]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

When [[Iterative magnitude pruning|iterative magnitude pruning]] rewinds the surviving weights to an early training step $k>0$ instead of to initialization, the subnetworks of standard ResNet-20 and VGG-16 on CIFAR-10 become stable at iterations 500 and 1000, and those of ResNet-50 and Inception-v3 on ImageNet become stable at epochs 5 and 6; in each case they become matching at rewinding points that closely coincide with these. The source reports that in all cases the subnetworks become stable sooner than the unpruned networks, substantially so for ResNet-50 (epoch 5 against 18) and Inception-v3 (epoch 6 against 28). The authors call these subnetworks matching rather than winning tickets because they are no longer randomly initialized.

```quote
Concretely, we perform IMP where we rewind to iteration $k>0$ after pruning. [...] Notably, networks whose IMP subnetworks were unstable when rewinding to iteration 0 become stable when rewinding later. IMP subnetworks of ResNet-20 and VGG-16 become stable at iterations 500 (0.8% into training) and 1000 (1.6%). Likewise, IMP subnetworks of ResNet-50 and Inception-v3 become stable at epochs 5 (5.5% into training) and 6 (3.5%). In all cases, the IMP subnetworks become stable sooner than the unpruned networks, substantially so for ResNet-50 (epoch 5 vs. 18) and Inception-v3 (epoch 6 vs. 28). [...] Notably, networks whose IMP subnetworks were not matching when rewinding to iteration 0 (Figure 7, right) become matching when rewinding later. Moreover, these rewinding points closely coincide with those where the subnetworks become stable. In summary, at these extreme sparsities, IMP subnetworks are matching when they are stable.
```

## Method

The procedure is iterative magnitude pruning with rewinding: train the dense network to step $k$, prune the lowest-magnitude remaining weights, rewind the surviving weights to their values at step $k$, and repeat. The ImageNet networks are pruned in one shot for efficiency; the other networks, including LeNet on MNIST, are pruned iteratively. Stability and matching are measured as in [[Iterative magnitude pruning finds matching subnetworks only when they are stable to SGD noise]].

## Remarks

The source reports that the rewinding points at which the subnetworks become matching closely coincide with those at which they become stable. It also reports that randomly pruned and reinitialized subnetworks remain unstable and non-matching at all rewinding points, with LeNet as an exception.
