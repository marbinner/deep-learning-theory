---
type: paper
title: Dimensionality Reduction by Learning an Invariant Mapping
authors: [Raia Hadsell, Sumit Chopra, Yann LeCun]
year: 2006
venue: IEEE Computer Society Conference on Computer Vision and Pattern Recognition (CVPR)
doi: 10.1109/CVPR.2006.100
summary: Introduces DrLIM, which learns a non-linear mapping of the inputs by a contrastive loss on pairs of similar and dissimilar inputs, and demonstrates it on MNIST and NORB.
review: draft
---

## What it shows

- A contrastive loss on pairs of inputs, not on single examples: a pair labelled similar is pulled together by the squared distance of its embeddings, and a pair labelled dissimilar is pushed apart, but contributes nothing once the distance exceeds a margin (Section 2.1, Equations (2), (3) and (4)).
- The term on dissimilar pairs is what prevents the collapsed solution: minimizing the distance of the similar pairs alone is made zero by mapping every input to a constant (Section 2.1).
- The mapping is a parametric function `G_W` trained by stochastic gradient descent through a siamese architecture of two copies that share their parameters (Sections 2.3 and 3.1).
- Learned mappings on MNIST digits, with neighborhoods from Euclidean distances (Section 3.2) and from Euclidean distances supplemented by prior knowledge of horizontal translations (Section 3.3), and on images of one airplane from NORB, with neighborhoods from the temporal continuity of the camera (Section 3.4); the mapping of Section 3.3 is invariant to horizontal translations, and that of Section 3.4 to the lighting conditions.
- A comparison with Locally Linear Embedding: on the Euclidean neighborhood graph of the translated MNIST set, LLE gives a degenerate embedding in which samples at different translations are completely separated (Section 3.3), and on the prior-knowledge graph of the NORB set its embedding is not invariant to lighting and its organization of azimuth and elevation does not reflect the real topology (Section 3.4).

## Limits

The evidence is qualitative: the paper reports the learned mappings as figures and gives no number that measures how well a mapping preserves the neighborhood relationships. The experiments are on two small image datasets, with a two-layer network and a small convolutional network; nothing is proved about the loss, the margin, or whether the optimization reaches a good mapping. The paper gives no value for the margin and no rule for choosing it.
