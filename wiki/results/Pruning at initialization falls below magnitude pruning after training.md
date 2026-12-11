---
type: result
summary: On ResNet-20 and VGG-16 for CIFAR-10 and ResNet-50 for ImageNet, pruning at initialization by magnitude, SNIP or GraSP in one shot, or by SynFlow iteratively, reaches lower accuracy than magnitude pruning after training.
rigor: empirical
provenance: published
source: "[[frankle2021pruning]]"
locator: "Abstract and Section 4"
assumes: ["[[Pruning at initialization (definition)]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[He initialization]]"]
unreported: [objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Pruning at initialization]]"]
review: draft
---

On ResNet-20 and VGG-16 for CIFAR-10, and on ResNet-50 for ImageNet, [[Pruning at initialization (definition)|pruning at initialization]] by the magnitude of the weights, by [[Connection sensitivity|SNIP]] or by GraSP in one shot, or by [[Synaptic saliency|SynFlow]] iteratively, reaches lower test accuracy than magnitude pruning after training at the same sparsity. The early methods match the accuracy of the unpruned network only at lower sparsities than magnitude pruning after training does, and on ResNet-20 and ResNet-50 no early method matches it at a non-trivial sparsity. The four methods do surpass random pruning at some or all of the sparsities tested, and no one of them is the best in every setting.

```quote
Although these methods surpass the trivial baseline of random pruning, we find that they remain below the accuracy of magnitude pruning after training. [...] Overall, the methods generally outperform random pruning; however, they cannot match magnitude pruning after training in terms of either accuracy or the sparsities at which they match full accuracy.
```

## Method

The networks are ResNet-20 and VGG-16 for CIFAR-10, and ResNet-50 for ImageNet, each trained by stochastic gradient descent with momentum 0.9, batch size 128 for the CIFAR-10 networks and 1024 for ResNet-50, weight decay $10^{-4}$, and a learning rate that falls by a factor of ten twice for the CIFAR-10 networks and three times for ResNet-50. The weights are drawn from the He-normal initialization. SNIP, GraSP, magnitude and random prune in one shot at the initialization, while SynFlow prunes iteratively over 100 iterations, removing a fraction of the remaining weights at each step. After pruning, each network is trained by repeating the whole learning rate schedule from the start. The benchmark magnitude pruning after training uses one-shot pruning, so that it is compared on equal terms with the early methods, which do not train between pruning steps. Every experiment is repeated five times on CIFAR-10 and three times on ImageNet, with different seeds, and the paper reports the mean and the standard deviation. The source also runs ResNet-18 on TinyImageNet, which is not a note of this wiki.

The matching sparsities, those at which magnitude pruning after training reaches the accuracy of the dense network, are 73.8% for ResNet-20, 93.1% for VGG-16 and 67.2% for ResNet-50. The early methods reach full accuracy on VGG-16 until 59% sparsity, against 93.1% for magnitude pruning after training; on ResNet-20 and ResNet-50 none of them does at a non-trivial sparsity. The paper does not report the loss function it trains with.


## Remarks

- The statement is an observation about the four settings, not a theorem about pruning at initialization in general. The source says that its purpose is to establish the state of the art and to set baselines (Section 1).
- The comparison is with one-shot magnitude pruning after training. The source notes that its one-shot accuracy is lower than that of work that uses iterative pruning, and uses the one-shot version so that the comparison with the early methods is fair (Section 3).
- The source reports that the methods' accuracy is below magnitude pruning after training on all four of its networks, including the ResNet-18 on TinyImageNet that this note does not record as a condition.
