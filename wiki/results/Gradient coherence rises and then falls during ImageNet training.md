---
type: result
summary: "On ImageNet, ResNet-18 gradient coherence starts high with real labels and falls to 1 as examples are fitted, while with random labels it rises to a peak and falls; Inception shows a similar trajectory."
rigor: empirical
provenance: published
source: "[[chatterjee2020making]]"
locator: "Section 5 and Figures 1 and 2; Appendix A"
assumes: ["[[ImageNet]]", "[[Randomised training labels]]", "[[No weight decay or data augmentation]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
quantity: ["[[Gradient coherence]]"]
about: ["[[Coherent gradients]]"]
review: draft
---

On [[ImageNet]] with ResNet-18 trained by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]], the [[Gradient coherence|coherence]] of per-example gradients on a fixed sample of $40{,}356$ training examples changes during training. With the real labels (0% noise) the coherence at the start of epoch 1 is very high, almost $10^{4}$, and decreases as more training examples are fitted, settling at $1$ after all examples are fitted. With all labels randomized (100% noise) the initial coherence is low, between $1$ and $10$, and rises steadily to a peak in epochs 40 to 60 between $10^{2}$ and $10^{3}$ before falling. With 50% randomized labels the behaviour is similar, and across the noise levels the coherence follows a broad rise and fall; the source also reports a similar increase and broad trajectory for Inception-V3, which does not show the strong initial transient of ResNet-18. The source calls the quantity `m`-coherence, where `m` is the sample size, and in the wiki's notation it is $n\alpha$ for a sample of $n$ examples.

```quote
Real Labels.
Our first experiment (shown in the second column of Figure 1 for reasons that will become clear shortly) measures the $\mcoherence$ (row 3) for training with 0% noise, i.e., the real ImageNet labels.
The initial coherence in epoch 1 is very high, almost $10^{4}$ and it decreases as more training examples get fit.

[...]

Random Labels.
Our second experiment (column 6) shows that with random labels, the initial coherence in epoch 1 is low (between 1 and 10). It increases steadily until it reaches a peak in epochs 40 to 60 (between $10^{2}$ and $10^{3}$) followed by a decrease.

[...]

The Overall Evolution. If we combine the data from early training (after the initial transient) with the rest of training (e.g., in row 3 we jointly view columns 1 and 2), we find a remarkably consistent pattern across all noise levels: $\mcoherence$ follows a broad parabolic trajectory (albeit with some local variation and noise) where it starts small (around 1), increases to a maximum, and then decreases back to 1.
Thus, there is always an initial increase in coherence, just on different timescales.

[...]

Impact of Architecture. We studied one other architecture, Inception, and found a similar increase in coherence and indeed a similar broad trajectory (Figure 2). We note here that Inception does not show the strong initial transient seen in ResNet.
```

## Method

The main experiments train ResNet-18 models on ImageNet with the original labels (0% noise) and with 50% or 100% of the training labels randomized; the original ImageNet validation set is used as the test set, with the real labels, in all cases (Section 5). Training uses SGD with momentum 0.9, batch size 4096 and the learning rate schedule of Goyal et al. (2017); data augmentation and weight decay are turned off. The coherence $\alpha$ and its rescaling by sample size are computed from per-example gradients on a fixed random sample of $m=40{,}356$ training examples for the whole model and for selected layers. The paper also reports additional runs with 25% and 75% noise in Appendix A, an early-training measurement at many steps of the first epoch, coherence on the validation examples, and experiments with Inception-V3 at input size $299\times 299$ trained with the same schedule. The source reports four further runs for sensitivity to initialization and minibatch construction.

## Remarks

- The source reports that the increase in coherence during training was surprising and not explained by the coherent gradients theory it tests; it says the reasons for the subsequent increase are not clear (Section 5) and that the theory does not explain where coherence comes from (Section 6).
- The source interprets the fall in coherence as expected from its zero-gradient lemma if the gradients of fitted examples become small.
- The observation does not report the initialization used for the networks.
