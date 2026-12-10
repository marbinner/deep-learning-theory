---
type: result
summary: In a two-layer network on CIFAR-10, the misalignment between the first-layer filter covariance and the input patch covariance stays small throughout training with real or random labels.
rigor: empirical
provenance: published
source: "[[maennel2020what]]"
locator: "Section 2.2, Figure 2"
about: ["[[Memorization of random labels]]", "[[Simplicity bias]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[He normal initialization with a scale factor]]"]
architectures: ["[[Convolutional networks]]"]
models: ["[[Two-layer network]]"]
review: draft
---

The measurements are those of the source. In a two-layer network with $256$ convolutional filters and $64$ fully connected nodes trained on CIFAR-10, the misalignment between the covariance of the first-layer filters and the covariance of the input patches stays small throughout training, for both real and random labels; the misalignment between the filters and a random orthonormal basis is much larger. The source reads this as the experimental counterpart of [[First-layer weights trained on random labels align with the input covariance]], and as holding also on real labels, where small image patches are nearly independent of the labels.

```quote
Figure 2: Plots of the misalignment scores of the filters of the first layer in a two-layer neural network (256 convolutional filters, 64 fully-connected nodes) when trained on CIFAR10 with either real or random labels. Throughout training, misalignment scores between the filters of the first layer and the data remain very small compared to those between filters and a random orthonormal basis.
```

## Method

The source trains a two-layer network ($256$ convolutional filters followed by $64$ fully connected nodes) on CIFAR-10 with either real or random labels for $40$ epochs at a learning rate of $0.01$ ([[Stochastic gradient descent (definition)|SGD]], with the momentum, batch size and schedule of the source's Appendix A.3), initializes its biases at zero and its other parameters with the He normal algorithm scaled by `init_scale` (Appendix A.3), and minimizes the cross-entropy loss ([[Cross-entropy loss]]). It plots, throughout training, the misalignment between the input patch covariance $C_{\mathrm{x}}$ and the first-layer filter covariance $C_{\mathrm{w}}$, together with the misalignment with respect to a random orthonormal basis as a comparison. The misalignment score is the source's own Definition 2, which is not defined in the wiki: it is non-negative, and zero exactly when the two matrices are aligned, in the sense [[Alignment of symmetric matrices]] defines.

> [!notation]
> - $C_{\mathrm{x}}$ — the covariance of the input patches, over which the first-layer filters are distributed.
> - $C_{\mathrm{w}}$ — the covariance of the first-layer filters after training.

## Remarks

- The finding is empirical and is about a single architecture on a single dataset; the source does not report how it varies across architectures or datasets.
- The source states the alignment holds for Gaussian inputs and an isotropic initialization in its Proposition 1, and its Appendix C proof assumes invariance under the full orthogonal group $O(d)$; the measurement on CIFAR-10 patches is evidence that the mechanism operates beyond that setting — an inference the article draws — and the source gives the near-independence of small patches as the intuition for why the alignment also appears on real labels.
- The source writes the two covariances as `\Sigma_x` and `\Sigma_w`; the wiki reserves $\Sigma$ for the covariance of the inputs, so this note writes them $C_{\mathrm{x}}$ and $C_{\mathrm{w}}$.