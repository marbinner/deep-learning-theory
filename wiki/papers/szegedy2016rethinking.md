---
type: paper
title: "Rethinking the Inception Architecture for Computer Vision"
authors:
  - Christian Szegedy
  - Vincent Vanhoucke
  - Sergey Ioffe
  - Jonathon Shlens
  - Zbigniew Wojna
year: 2016
venue: "Proceedings of the IEEE Conference on Computer Vision and Pattern Recognition (CVPR), 2016, pp. 2818–2826"
arxiv: "1512.00567"
summary: Proposes factorized convolutions and aggressive regularization for the Inception architecture, including label smoothing, which mixes the one-hot label with a fixed distribution over the classes, uniform in its experiments.
review: draft
---

## What it shows

- It proposes label-smoothing regularization: the one-hot ground-truth distribution over the classes is replaced by a mixture of it with a fixed distribution over the labels, in the experiments the uniform one, with the smoothing parameter as the weight of the second (Section 7). The same section shows that the smoothed cross-entropy is a weighted sum of the ordinary cross-entropy and the cross-entropy with the uniform distribution.
- It reports that on ILSVRC 2012 with $1000$ classes, label smoothing with a smoothing parameter of 0.1 improves the top-1 and top-5 error by about $0.2\%$ absolute over the same Inception-v2 network trained with RMSProp (Section 7 and Table 3).
- It proposes a factorization of convolutions into smaller and asymmetric ones and a grid-size reduction that avoids a representational bottleneck, and assembles them into Inception-v2, whose last row of Table 3, which adds a batch-normalized auxiliary classifier, it calls Inception-v3 (Sections 3, 5, 6 and 10).

## Limits

The paper gives no theorem about label smoothing. Its account of why it helps is that every target probability stays positive, so that the largest logit cannot outgrow the others, and that the loss adds the cross-entropy with the uniform distribution (Section 7). The gain is reported for one architecture and one dataset at one set of hyperparameters (Section 7 and Table 3).
