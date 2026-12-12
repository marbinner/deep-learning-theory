---
type: result
summary: On CIFAR-10 and CIFAR-100, aligning the neurons of two networks before fitting a connecting curve gives a curve whose accuracy is higher than that of the unaligned curve, at its worst point and on average.
rigor: empirical
provenance: published
source: "[[tatro2020optimizing]]"
locator: "Section 4 and Table 1"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Independent random initializations]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Permutation symmetry and model merging]]", "[[Mode connectivity]]"]
review: draft
---

[[tatro2020optimizing]] align the neurons of two independently trained networks by the correlation of their post-activations, then fit a quadratic Bézier curve between the aligned networks. On [[CIFAR-10]] and [[CIFAR-100]], for TinyTen, ResNet32 and GoogLeNet, the aligned curve has a higher minimum accuracy than the unaligned curve and an average that is higher or equal. For TinyTen on CIFAR-10 the average accuracy along the curve rises from 87.4% to 88.5% and the minimum from 82.8% to 87.8%; for TinyTen on CIFAR-100 the average rises from 56.0% to 58.7% and the minimum from 53.2% to 57.7%. The paper also reports that aligning post-activations by correlation outperforms aligning pre-activations by $L_2$ distance.

```quote
Aligned curves clearly outperform the unaligned curves of (Garipov et al., 2018).
```

## Method

The endpoint networks are trained with [[Stochastic gradient descent (definition)|SGD]] at learning rate $0.1$, decayed by a factor of $0.5$ every 20 epochs, with weight decay $5\times10^{-4}$ for 250 epochs, on CIFAR-10 and CIFAR-100 with the [[Cross-entropy loss|cross-entropy loss]]. The alignment is computed from a subset of the training data: for each layer, the correlation matrix of the post-activations of the two networks is computed and the assignment that maximizes it is solved with the Hungarian algorithm, then the weights of the second network are permuted accordingly. The paper reports that for CIFAR-100 the permutation was the same for subsets of 2,500, 5,000 and 10,000 examples (Section 3.1). The connecting curve is a quadratic Bézier curve whose control point is learned; the table reports the average and the minimum accuracy along the curve, with three independent model pairs for each architecture and dataset (Section 4 and Algorithm 1).

## Remarks

- The result is empirical, and the quoted sentence is the caption of the table that reports it; the numbers are in Table 1, not in a passage of the text.
- The comparison is between two curves, both fitted with the same procedure, one from the aligned and one from the unaligned endpoint. The alignment changes the endpoint and therefore the curve, and the paper reports that alignment also makes the intermediate activations along the curve more similar to the endpoint activations (Figure 1).
- The paper aligns networks of the same architecture and does not merge their weights; the curve is a path, not a single averaged model. The step from an aligned curve to an aligned average is the one that [[Permutation alignment of two networks]] and [[ainsworth2023git]] take.
- The source also reports results on Tiny ImageNet and on adversarially trained models; this note states the CIFAR-10 and CIFAR-100 measurements only.
