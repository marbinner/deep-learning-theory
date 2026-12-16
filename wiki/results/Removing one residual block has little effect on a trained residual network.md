---
type: result
summary: In trained residual networks on CIFAR-10 and ImageNet, deleting the residual module of one block at test time changes error little, while deleting a layer of VGG reduces it to chance.
rigor: empirical
provenance: published
source: "[[veit2016residual]]"
locator: "Section 4.1, Figures 3 and 4"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]", "[[Residual connection]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

In trained residual networks on [[CIFAR-10]] and [[ImageNet]], deleting the residual module of one block at test time, leaving the skip connection in place, has little effect on error, whereas deleting any layer of a 15-layer VGG network on CIFAR-10 reduces its performance to chance. Removing a downsampling block has a modest effect. The source trains 110-layer (54-module) pre-activation residual networks on CIFAR-10 and 200-layer (66-module) residual networks on ImageNet with the standard training strategy of He et al. 2016, without stochastic depth.

```quote
Deleting individual layers from VGG and a residual network on CIFAR-10. VGG performance drops to random chance when any one of its layers is deleted, but deleting individual modules from residual networks has a minimal impact on performance. Removing downsampling modules has a slightly higher impact. [...] As a motivating experiment, we will show that not all transformations within a residual network are necessary by deleting individual modules from the neural network after it has been fully trained. [...] The results are shown in Figure 4. As expected, deleting any layer in VGG reduces performance to chance levels. Surprisingly, this is not the case for residual networks. Removing downsampling blocks does have a modest impact on performance (peaks in Figure 4 correspond to downsampling building blocks), but no other block removal lead to a noticeable change. [...] Experiments on ImageNet show comparable results, as seen in Figure 4.
```

## Method

Empirical. After training, each residual module $f_i$ is removed from one building block, changing the block from $y_i = y_{i-1} + f_i(y_{i-1})$ to $y_i' = y_{i-1}$ while leaving the skip connection or downsampling projection in place. The CIFAR-10 network has 110 layers (54 modules) with pre-activation modules; the ImageNet network has 200 layers (66 modules); the comparison network is a 15-layer VGG with 128 channels in every layer. The experiments are at test time; no stochastic depth or other perturbation is used during training. The source says experiments on ImageNet show comparable results, and that deleting downsampling blocks has a modest effect.

## Remarks

- The effect is not zero: the source reports a modest impact from removing downsampling blocks, and the statement says little effect rather than none.
- The source does not report the initialization, the loss or the optimizer of these runs in this section, beyond citing the standard training strategy of He et al. 2016; it reports the depths and module counts.
