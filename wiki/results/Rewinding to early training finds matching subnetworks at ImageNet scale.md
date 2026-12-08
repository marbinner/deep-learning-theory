---
type: result
summary: Rewinding the surviving weights to an early training step rather than to initialization makes iterative magnitude pruning find matching subnetworks for ResNet-50 and Inception-v3 on ImageNet.
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Sections 4.3 and 5"
uses: ["[[Iterative magnitude pruning]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

When [[Iterative magnitude pruning|iterative magnitude pruning]] rewinds the surviving weights to an early training step $k>0$ instead of to initialization, the subnetworks of standard ResNet-20 and VGG-16 on CIFAR-10 become stable at iterations 500 and 1000, and those of ResNet-50 and Inception-v3 on ImageNet become stable at epochs 5 and 6; in each case they become matching at rewinding points that closely coincide with these. In all cases the subnetworks become stable sooner than the unpruned networks. The authors call these subnetworks matching rather than winning tickets because they are no longer randomly initialized.

## Method

The procedure is iterative magnitude pruning with rewinding: train the dense network to step $k$, prune the lowest-magnitude remaining weights, rewind the surviving weights to their values at step $k$, and repeat. The ImageNet networks are pruned in one shot for efficiency; the CIFAR-10 networks are pruned iteratively. Stability and matching are measured as in [[Iterative magnitude pruning finds matching subnetworks only when they are stable to SGD noise]].

## Remarks

The source reports that the rewinding points at which the subnetworks become matching closely coincide with those at which they become stable. It also reports that randomly pruned and reinitialized subnetworks remain unstable and non-matching at all rewinding points, with LeNet as an exception.
