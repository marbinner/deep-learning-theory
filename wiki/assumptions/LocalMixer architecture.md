---
type: assumption
summary: The LocalMixer architecture combines linear token mixing, grouped channel mixing, local normalization and many local losses.
axis: architecture
source: "[[ren2023scaling]]"
locator: "Section 5 and Table 2"
review: draft
---

**LocalMixer** is a feed-forward vision architecture made of mixer blocks with linear token mixing, channel groups, local layer normalization before and after linear layers, and replicated local losses over spatial patches and channel groups. The source uses two configurations for MNIST (S/1/1 and M/1/16), two for CIFAR-10 (M/8/16 and L/8/64) and one for ImageNet (L/32/64), with channel counts and group counts listed in its Table 2.

```quote
Forward gradient learning computes a noisy directional gradient and is a biologically plausible alternative to backprop for learning deep neural networks. However, the standard forward gradient algorithm, when applied naively, suffers from high variance when the number of parameters to be learned is large. In this paper, we propose a series of architectural and algorithmic modifications that together make forward gradient learning practical for standard deep learning benchmark tasks. We show that it is possible to substantially reduce the variance of the forward gradient estimator by applying perturbations to activations rather than weights. We further improve the scalability of forward gradient by introducing a large number of local greedy loss functions, each of which involves only a small number of learnable parameters, and a new MLPMixer-inspired architecture, LocalMixer, that is more suitable for local learning. Our approach matches backprop on MNIST and CIFAR-10 and significantly outperforms previously proposed backprop-free algorithms on ImageNet.
```

## Remarks

The source describes LocalMixer as MLP-Mixer inspired. The architecture is designed for local forward-gradient learning: token mixing and channel mixing are arranged so that many small groups each receive a separate local loss.
