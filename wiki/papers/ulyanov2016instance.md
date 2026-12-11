---
type: paper
title: "Instance Normalization: The Missing Ingredient for Fast Stylization"
authors:
  - Dmitry Ulyanov
  - Andrea Vedaldi
  - Victor Lempitsky
year: 2016
venue: "arXiv preprint"
arxiv: "1607.08022"
summary: Introduces instance normalization, which standardizes each channel of each example over its spatial positions, and reports that replacing batch normalization with it in fast style-transfer generators improves the generated images.
review: draft
---

## What it shows

- It defines instance normalization, which it also calls contrast normalization: the activations of one channel of one image are centred and divided by their standard deviation over the spatial positions of that image and channel alone, rather than over the whole batch as in batch normalization (Section 2, Eq. 3).
- It replaces batch normalization with instance normalization everywhere in the generator network of the fast stylization method of Ulyanov et al. (2016) and keeps the instance normalization at test time (Section 2), where batch normalization is frozen and simplified out (Section 1).
- The stated reason is that the result of stylization should not, in general, depend on the contrast of the content image, so the generator should discard contrast information in the content image; the paper says that this prevents instance-specific mean and covariance shift and simplifies learning (Section 2, with Figure 2).
- It retrains the two generator architectures of Ulyanov et al. (2016) and Johnson et al. (2016) with the same hyperparameters, with batch normalization replaced by instance normalization, and reports that both improve qualitatively, with the residual architecture of Johnson et al. (2016) somewhat more efficient, and adopts it for the examples it shows (Section 3, Figures 4 and 5).
- It concludes that the replacement dramatically improves the performance of certain deep networks for image generation, and calls the result suggestive (Section 4).

## Limits

- The evidence is qualitative: it is the stylized images of Figures 3, 4 and 5, of which Figures 3 and 5 are the comparisons, and the paper reports no quantitative measure of image quality and no experiment beyond the two style-transfer generators.
- The paper states no theorem, and its account of why the normalization helps is the motivation it starts from, not something it establishes.
- The note is short; its abstract points to the full paper at arXiv:1701.02096.
- It says that the authors were experimenting with similar ideas for image discrimination tasks and reports nothing about them, so it shows nothing about tasks other than image generation.
