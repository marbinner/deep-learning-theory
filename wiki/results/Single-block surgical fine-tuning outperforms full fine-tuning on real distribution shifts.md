---
type: result
summary: On nine real-world distribution shifts, tuning one block of a ResNet or CLIP ViT-B/16 beats full fine-tuning on every domain, with the best block earlier for input-level shifts and later for feature- and output-level shifts.
rigor: empirical
provenance: published
source: "[[lee2022surgical]]"
locator: "Section 2.1, Figure 2 and Table 1"
assumes: ["[[Nine distribution-shift benchmarks for supervised fine-tuning]]", "[[Source-pretrained convolutional and CLIP backbones]]", "[[Early-stopped fine-tuning with a learning-rate sweep]]", "[[Surgical fine-tuning (definition)]]"]
unreported: [objective]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
about: ["[[Layerwise costs of adaptation]]"]
review: draft
---

On each of the nine distribution shifts of [[Nine distribution-shift benchmarks for supervised fine-tuning]], the source compares [[Surgical fine-tuning (definition)|surgical fine-tuning]] of one block of the network (freezing all other parameters) against full fine-tuning of all parameters, starting from the source-pretrained models of [[Source-pretrained convolutional and CLIP backbones]] and using the schedule of [[Early-stopped fine-tuning with a learning-rate sweep]]. The models are convolutional ResNets or a CLIP ViT-B/16.

Two findings hold across the nine domains:

- Tuning one block outperforms full fine-tuning on the target distribution on every domain.
- The best block depends on the type of shift: the first block for input-level shifts, a middle block for feature-level shifts, and the last layer for output-level shifts. On the natural shifts, the earliest embedding layer works best for Camelyon17 ($95.6\%$ against $92.3\%$ for full fine-tuning) and later attention blocks work best for FMoW (the last three blocks reach $44.9\%$ against $38.9\%$ for full fine-tuning, Table 1).

```quote
Experimental results.
Results in Figure 2 show that on every domain, surgically fine-tuning one block of the network outperforms tuning all parameters on the target distribution.
We note that even matching full fine-tuning performance with surgical fine-tuning would indicate that ignoring some gradients is harmless; these results show that ignoring some gradients has a positive effect.
Furthermore, we find that the best block to fine-tune is different across settings, depending on the nature of the distribution shift between source and target data.
Datasets with an input-level shift are best handled by tuning the first network block, and similarly for feature-level shifts with a middle block and output-level shifts with the last layer.
```

## Method

The nine real-world shifts are CIFAR-10 to CIFAR-10-C, ImageNet to ImageNet-C, Living-17, Entity-30, CIFAR-Flip, Waterbirds, CelebA, Camelyon17 and FMoW (Section 2.1 and Appendix A.3). The networks are ResNet-26 trained from scratch on CIFAR-10 for CIFAR-C and CIFAR-Flip, ResNet-50 pretrained on ImageNet for the other ResNet experiments, and CLIP ViT-B/16 for Camelyon17 and FMoW; after initialization each is pretrained on the source distribution and fine-tuned on a small labeled target set. Surgical fine-tuning tunes either one of the convolutional blocks (three blocks for ResNet-26, four for ResNet-50), one of the embedding/attention blocks of CLIP ViT-B/16, or the last linear layer, while freezing the rest; full fine-tuning updates all parameters. Target accuracies are reported as the relative accuracy over full fine-tuning in Figure 2 and as absolute accuracies in Table 1, with standard errors in Figure 2 and standard deviations in Table 1 over three seeds. The fine-tuning schedule is Adam with three learning rates for most tasks, and SGD with cosine annealing and a learning-rate sweep for Camelyon17 and FMoW (Appendix A.4). The source does not name the classification loss.

## Remarks

- The comparison is between contiguous blocks and the last layer, not arbitrary subsets of layers, and does not impose a fixed total parameter budget beyond choosing one block or all layers.
- The ordering of blocks by shift type is an empirical pattern across the nine domains; the source's theory explains special cases through two-layer constructions, not the full ResNet/ViT result.
- The natural-shift labels (Camelyon17 as input-level, FMoW as feature-level) are the source's interpretation of the shifts, not a separate label in the data.
- The result is on the target distributions of these nine tasks, with the architectures and schedules listed above; it does not assert that a single block always suffices for every shift or that full fine-tuning cannot tie a block on another dataset.
