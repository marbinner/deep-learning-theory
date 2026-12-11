---
type: result
summary: On VGG and ResNet networks for CIFAR-10 and CIFAR-100, iterative synaptic flow pruning, which uses no data, reaches higher accuracy than SNIP, GraSP, magnitude and random pruning at high compression and does not collapse a layer.
rigor: empirical
provenance: published
source: "[[tanaka2020pruning]]"
locator: "Section 7"
assumes: ["[[Pruning at initialization (definition)]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[He initialization]]"]
unreported: [objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Pruning at initialization]]"]
review: draft
---

On VGG-11, VGG-16, ResNet-18 and WideResNet-18 for CIFAR-10 and CIFAR-100, iterative pruning by [[Synaptic saliency|synaptic flow]], which uses no training data, reaches higher test accuracy than SNIP, GraSP, magnitude pruning and random pruning at compression ratios above about thirty, and it does not empty a layer up to the maximal compression of the network. The other methods suffer a sudden drop in accuracy at high compression, which the source calls layer collapse.

```quote
Notably, this algorithm makes no reference to the training data and consistently competes with or outperforms existing state-of-the-art pruning algorithms at initialization over a range of models (VGG and ResNet), datasets (CIFAR-10/100 and Tiny ImageNet), and sparsity constraints (up to $99.99$ percent). [...] Consistently, SynFlow outperforms the other algorithms in the high compression regime ($10^{1.5}<\rho$) and demonstrates more stability, as indicated by its tight intervals.
```

> [!notation]
> - $\rho$ — the compression ratio: the number of parameters of the dense network divided by the number left after pruning.
> - $\alpha$ — the exponent of the compression ratio, $\rho = 10^{\alpha}$.
> - $N$ — the number of pruning iterations.

## Method

The networks are VGG-11 and VGG-16, ResNet-18 and WideResNet-18, with the convolutional and linear weights pruned and the biases and batch normalization parameters left in place. The weights are drawn from the Kaiming-normal initialization with zero biases. The compression ratio $\rho$ is the number of parameters of the dense network divided by the number left, and the experiments sweep $\rho = 10^{\alpha}$ for $\alpha = 0, 0.25, \dots, 4$. Each method scores the weights and removes the lowest scores globally, and SynFlow repeats the scoring and removal for 100 iterations, with the threshold at the $(1-\rho^{-k/N})$ percentile in iteration $k$ of $N$. The score of SynFlow is computed from the objective $\mathcal{R}_{\mathrm{SF}} = \mathbf{1}^\top \bigl( \prod_{l=1}^{L} \lvert W^{(l)} \rvert \bigr) \mathbf{1}$ on an input of ones, which needs no data. Each experiment is run three times with different seeds, and the paper reports the mean and the range. The source also runs TinyImageNet, which is not a note of this wiki, and it does not report the loss function.


## Remarks

- The statement is an observation about the twelve combinations of model and dataset that the source runs; this note records the two datasets of the wiki and the four networks, and the source also runs TinyImageNet.
- The source proves that iterative, positive, conservative scoring with global masking reaches the maximal compression without emptying a layer (Theorem 3). The experiments show the same for SynFlow, and the theorem is what the algorithm is designed from; this note records the observation, not the theorem.
- The score of SynFlow is the $\ell_1$ path norm of the network: the product of the magnitudes of the weights along every path from an input to an output, summed over the paths. The source reports that this is a generalization of the magnitude score, which keeps the individual weights rather than their products along paths (Section 6).
