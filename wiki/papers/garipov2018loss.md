---
type: paper
title: "Loss Surfaces, Mode Connectivity, and Fast Ensembling of DNNs"
authors: [Timur Garipov, Pavel Izmailov, Dmitrii Podoprikhin, Dmitry Vetrov, Andrew Gordon Wilson]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1802.10026"
summary: Shows that independently trained deep networks are joined by simple curves of nearly constant training loss and test error, and uses this geometry to build fast geometric ensembles.
review: draft
---

## What it shows

- The optima of deep networks are connected by simple curves over which training and test accuracy are nearly constant. The paper finds them by fixing two independently trained networks as the endpoints of a parametric curve and minimizing the average training loss along it; the curves are a polygonal chain with one bend or a quadratic Bezier curve (Sections 3 and 4).
- The observation covers VGG-16, ResNet-158 and Wide ResNet-28-10 on CIFAR-10, VGG-16 and ResNet-164 on CIFAR-100, a fully connected network on MNIST and a recurrent network on PTB. A straight line segment between the same endpoints has much higher error: up to 90% in the centre of the segment for VGG-16 on CIFAR-10, and at worst 80% and 66% along the segments for ResNet-158 and Wide ResNet-28-10 (Section 4 and Table 2).
- The curves are not unique: two polygonal chains found from different random seeds for the same endpoints have turning points far apart (Section 4).
- Points sampled along a curve make diverse predictions: an ensemble of 50 points on a polygonal chain between two ResNet-164 networks on CIFAR-100 reaches 21.03% test error, against 22.0% for the two endpoints and 21.01% for three independently trained networks; temperature scaling brings the curve ensemble to 20.7% (Appendix A.6).
- Inspired by the geometry, Fast Geometric Ensembling (FGE) collects networks in the middle of short learning-rate cycles, at the minimum learning rate, around a trained solution. It improves over Snapshot Ensembles on CIFAR-10 and CIFAR-100 and lowers the top-1 error of a pretrained ResNet-50 on ImageNet from 23.87% to 23.31% in five epochs (Sections 5 and 6).

## Limits

The paper reports experiments, not a theorem: it does not prove that a low-loss connecting curve exists for a given architecture or that the curve-finding procedure converges to one. The curves are found with a free bend and are not unique, and some curves have a higher test error at some points than at their endpoints (Table 2). Curve finding on ImageNet is not reported; the ImageNet experiment applies FGE to a pretrained network (Section 6.1). The paper does not give a theoretical explanation of why the curves exist.
