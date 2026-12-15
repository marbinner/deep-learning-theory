---
type: result
summary: "On ImageNet, Gaussian smoothing of a ResNet-50 base classifier at noise level 0.25 reaches an approximate certified top-1 accuracy of 49% at l2 radius 0.5."
rigor: empirical
provenance: published
source: "[[cohen2019certified]]"
locator: "Abstract, Section 4 and Table 1"
assumes: ["[[ImageNet]]", "[[Gaussian smoothing of a classifier]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, regime]
shows: ["[[Certified robustness (definition)]]"]
review: draft
---

On [[ImageNet]], with a ResNet-50 convolutional network as the base classifier, Gaussian smoothing at noise level $\sigma=0.25$ reaches an approximate certified top-1 accuracy of 49% at an $\ell_2$ radius of 0.5, against a standard top-1 accuracy of 67% for the same smoothed classifier (Table 1). The base classifier is trained by minimizing the [[Cross-entropy loss|cross-entropy loss]] with Gaussian data augmentation at the same noise level and random cropping and flipping, using [[Stochastic gradient descent (definition)|stochastic gradient descent]] (Section 3.3 and Appendix J.2). Certification is done on a subsample of 500 ImageNet validation images with failure probability $\alpha=0.001$ and 100,000 Monte Carlo samples for estimation (Section 4 and Table 1).

> [!notation]
> - $\alpha$ — the failure probability of the Monte Carlo certificate: the probability that the certified radius is not valid.

```quote
We use randomized smoothing to obtain an ImageNet classifier with e.g. a certified top-1 accuracy of 49% under adversarial perturbations with $\ell_{2}$ norm less than 0.5 (=127/255).
```

## Method

The base classifier is the ResNet-50 of torchvision, trained with random horizontal flips, random crops, and Gaussian data augmentation at variance $\sigma^2$ for the noise level $\sigma$ of the smoothed classifier, with synchronous SGD on four GPUs (Appendix J.2 and Section 3.3). Certification uses the Monte Carlo procedure of the source: 100 samples for selecting the candidate class and 100,000 samples for the lower confidence bound, with failure probability $\alpha=0.001$; every 100th image of the ImageNet validation set is certified, for 500 images in total (Section 4 and Appendix J.2). The certified accuracy reported is approximate: the source omits the step converting it to a lower bound on the true certified accuracy, and says that the difference is negligible at this $\alpha$ (Section 4 and Appendix H.2). The source reports no initialization of the base classifier and does not state a condition on the regime beyond the fixed sizes of the experiment.

## Remarks

- The source writes the noise vector as `\varepsilon`; this note writes it $\xi$ in the notes on Gaussian smoothing. The quote keeps the source's symbols.
- The standard accuracy of the same smoothed classifier at $\sigma=0.25$ is 67% (Table 1), so the certified accuracy of 49% is below the standard accuracy. The $\sigma$ is the noise level used both for training the base classifier and for defining the smoothed classifier in the reported experiments (Section 3.3).
- The source also reports approximate certified accuracies on CIFAR-10 with a 110-layer residual network (Figure 6 and Appendix E) and compares its bound with the smaller bounds derived from Lecuyer et al. and Li et al. (Figure 8), which are not part of this statement.
