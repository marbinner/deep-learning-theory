---
type: paper
title: "An Alternative Probabilistic Interpretation of the Huber Loss"
authors: ["Gregory P. Meyer"]
year: 2021
venue: "2021 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR)"
arxiv: "1911.02088"
doi: 10.1109/cvpr46437.2021.00522
summary: Proposes an alternative probabilistic interpretation of the Huber loss as an upper bound on the Kullback-Leibler divergence between Laplace distributions, and uses it to choose the loss's transition point.
review: draft
---

## What it shows

- It reviews the Huber loss, which [[huber1964robust]] introduced as a compromise between the absolute and squared losses, and states it as quadratic for $|r| \le \alpha$ and linear beyond, with transition point $\alpha$ (Section 3.1, Equation 4).
- It interprets minimizing the Huber loss as minimizing an upper bound on the Kullback-Leibler divergence between Laplace distributions, one for the noise in the ground-truth and one for the noise in the prediction (Section 4).
- It relates the transition point of the loss to the scales of those Laplace distributions and to the amount of noise in the ground-truth data (Sections 4 and 5).
- It demonstrates on a toy polynomial-fitting problem that the optimal transition point is closely related to the scale of the label noise, and on the Faster R-CNN and RetinaNet object detectors that the interpretation improves performance without an exhaustive hyper-parameter search (Sections 5 to 7).

> [!notation]
> - $\alpha$ — the transition point of the Huber loss in the source.
> - $r$ — the residual of a prediction.

## Limits

- The interpretation assumes that the noise in the ground-truth and in the prediction is Laplace, and the experiments are a toy problem and two object detectors; the paper proves a two-sided bound (20) between the Huber loss and the Laplace-based loss for every residual (Appendix C), but it does not claim an equality, and the derivation assumes Laplace noise.
- The paper is about the interpretation and the choice of the transition point, not about the introduction of the loss, which it attributes to Huber (1964).
