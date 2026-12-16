---
type: assumption
summary: "The observations are images from the MNIST and CelebA datasets, modelled by a Gaussian observation model for unlabelled density estimation."
axis: data
source: "[[lucas2019dont]]"
locator: "Section 6.2"
review: draft
---

The observations are images from the MNIST and CelebA datasets, used for unlabelled density estimation with a Gaussian observation model. The source preprocesses the images by uniform dequantization and a nonlinear logit transformation; the experiment also reports models trained directly in pixel space (Section 6.2 and Appendix E).

```quote
We explored how the analysis of the linear VAEs extends to deep nonlinear models. To do so, we trained VAEs with Gaussian observation models on the MNIST [27] and CelebA [28] datasets. We apply uniform dequantization as in Papamakarios et al. [31] in each case. We also adopt the nonlinear logit preprocessing transformation from Papamakarios et al. [31] to provide fair comparisons with existing work. We also report results of models trained directly in pixel space in the appendix (there is no significant difference for the hypotheses we test).
```

## Remarks

- The source uses 64 by 64 pixel CelebA images in the deep convolutional VAE of Section 6.2.
- The dataset condition here fixes only the data; the observation variance, network sizes and optimizer are stated in the result and its method.
