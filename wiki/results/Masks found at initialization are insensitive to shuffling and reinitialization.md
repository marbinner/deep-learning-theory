---
type: result
summary: On CIFAR-10 and ImageNet, the masks found at initialization by magnitude, SNIP, GraSP or SynFlow keep or improve their accuracy when shuffled within each layer or when the kept weights are redrawn.
rigor: empirical
provenance: published
source: "[[frankle2021pruning]]"
locator: "Section 5"
assumes: ["[[Pruning at initialization (definition)]]", "[[CIFAR-10]]", "[[ImageNet]]", "[[He initialization]]"]
unreported: [objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Pruning at initialization]]"]
review: draft
---

On ResNet-20 and VGG-16 for CIFAR-10, and on ResNet-50 for ImageNet, the pruning masks that magnitude, [[Connection sensitivity|SNIP]], GraSP and [[Synaptic saliency|SynFlow]] find at initialization keep or improve their accuracy under two ablations: when the mask is randomly shuffled within each layer, so that only the fraction of weights pruned in each layer survives, and when the kept weights are drawn anew from the same initialization distribution. Both ablations lower the accuracy of magnitude pruning after training.

```quote
All methods maintain accuracy or improve when randomly shuffled (Figure 4, orange line). In other words, the useful information these techniques extract is not which individual weights to remove, but rather the layerwise proportions by which to prune the network. [...] However, all early pruning techniques are unaffected by reinitialization (green line): accuracy is the same whether the network is trained with the original initialization or a newly sampled initialization.
```

## Method

The networks, datasets, optimizer and initialization are those of [[Pruning at initialization falls below magnitude pruning after training]]. For the shuffling ablation, the mask of each layer is permuted at random within that layer, which keeps the number of weights pruned in each layer and changes which weights they are. For the reinitialization ablation, the kept weights are replaced by fresh draws from the same distribution as the original initialization and the network is trained again. The experiments are repeated five times on CIFAR-10 and three times on ImageNet, with different seeds. The source reports the ablation on ResNet-20, VGG-16, ResNet-18 and ResNet-50; this note records the two settings whose datasets it can name, and the source also runs ResNet-18 on [[Tiny ImageNet]].


## Remarks

- The source reads the two ablations as evidence that the useful part of the pruning decisions is the fraction of weights removed in each layer rather than the identity or the values of the weights. It does not show that every mask that keeps those fractions does as well; it shows that these masks can be replaced by random ones at the same per-layer fractions in its experiments (Section 5).
- The statement is an observation, and the paper says that it does not identify a cause for the insensitivity, which it leaves as an open question (Section 7).
- The source notes one exception to the insensitivity: SynFlow prunes entire convolutional channels at a higher rate than the other methods, and shuffling its mask can improve its accuracy at extreme sparsity because the shuffling undoes part of that neuron collapse (Section 5).
- The contrast with pruning after training is what the source uses to argue that the behaviour is specific to the initialization: when SNIP, SynFlow and magnitude pruning are applied after initialization, their accuracy improves and they become sensitive to the two ablations; GraSP is the exception, improving little when pruning after initialization and sensitive to the shuffling ablation on VGG-16 and ResNet-18, though the changes in accuracy are small (Section 6 and Appendix F).
