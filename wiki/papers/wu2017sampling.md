---
type: paper
title: Sampling Matters in Deep Embedding Learning
authors: [Chao-Yuan Wu, R. Manmatha, Alexander J. Smola, Philipp Krähenbühl]
year: 2017
venue: IEEE International Conference on Computer Vision (ICCV)
arxiv: "1706.07567"
summary: Shows sampling matters as much as the loss, and proposes distance weighted sampling and a margin loss that beats the triplet loss on three retrieval datasets and the contrastive loss on Stanford Online Products, reaching 98.37% on LFW.
review: draft
---

## What it shows

- States the contrastive loss on pairs of examples, with a positive pair pulled together by the square of its distance and a negative pair pushed beyond a constant margin (Section 3).
- Attributes the contrastive loss to [[hadsell2006dimensionality]] (Section 1, reference [11]).
- States the drawback of that constant margin: one margin for all negative pairs embeds visually diverse classes in the same small space as visually similar ones (Section 3).
- Shows that the sampling of pairs matters as much as the loss: the contrastive loss with semi-hard sampling comes close to the triplet loss, while with random sampling it is far behind, on Stanford Online Products (Section 5.1, Table 1).
- Proposes distance weighted sampling, which draws negative pairs uniformly in distance rather than uniformly over the pairs, and measures the variance of the gradient it produces against random, semi-hard and hard negative mining (Section 4, Figure 3).
- Proposes a margin-based loss with a learned boundary between positive and negative pairs, and reports that it outperforms the triplet loss, the lifted structure loss and the n-pair loss on Stanford Online Products, CARS196 and CUB200-2011, and the contrastive loss on Stanford Online Products, and that it reaches 98.37% on LFW when trained on CASIA-WebFace (Sections 5.1 and 5.2, Tables 1 to 7).
- Reports that the contrastive loss is the one loss for which distance weighted sampling did not help, and that it is very sensitive to its hyperparameters (Section 5.1).

## Limits

The paper proves nothing about any of the losses: its statements about sampling and about the losses are measurements on four datasets with ResNet-50, and in the ablation study each method is ranked at its best epoch over 100 epochs of training (Sections 5 and 5.1). The paper reports that no well-performing hyperparameter was found for the contrastive loss with distance weighted sampling (Section 5.1). The face-verification result is on one training set and one test set, with the verification threshold chosen on nine of the ten splits of LFW (Section 5).
