---
type: paper
title: "Robustness in deep learning: The good (width), the bad (depth), and the ugly (initialization)"
authors: [Zhenyu Zhu, Fanghui Liu, Grigorios G. Chrysos, Volkan Cevher]
year: 2022
venue: "NeurIPS 2022"
arxiv: "2209.07263"
summary: Proves bounds on the average robustness of deep ReLU networks in terms of width, depth and initialization, with depth helping under LeCun initialization and hurting under He and NTK initializations in the lazy regime.
review: draft
---

## What it shows

- Defines the perturbation stability of a network as the expected size of the first-order change of its output under a perturbation of a fixed radius drawn uniformly from the ball, and uses it as a measure of average robustness (Definition 1, Eq. (1)).
- For a deep fully connected ReLU network with Gaussian weights whose variance each initialization fixes, proves upper bounds on the perturbation stability under the LeCun, He and NTK initializations, which differ only in those variances (Section 3.1, Table 1).
- In the lazy training regime, reports that robustness first worsens and then improves as the width grows, with a phase transition, and that depth helps robustness exponentially under LeCun initialization while it hurts robustness polynomially under He and NTK initializations (Section 1, Table 1).
- Under the non-lazy training regime, proves that the width of a two-layer ReLU network benefits robustness (Section 4.3).
- Reports experiments on MNIST with fully connected ReLU networks over widths from $2^4$ to $2^{14}$ and depths $2, 4, 6, 8, 10$ (Section 5), extended to convolutional networks with depths $4, 6, 8, 10$ in Appendix E.3, which follow the predicted trends; CIFAR-10 and CIFAR-100 appear only in a clean-accuracy comparison with ResNet-110 (Appendix E.1, Table 4).

## Limits

- The bounds are upper bounds on the perturbation stability, a first-order average measure of robustness; the paper says the non-lazy analysis is restricted to two-layer networks because the regime is intractable in general (Section 1).
- The LeCun initialization it uses has Gaussian weights of variance one over the fan-in (Section 5.1, Table 1); the paper cites LeCun et al. (2012) for it, and the variance is the same as in [[lecun1998efficient]], which leaves the shape of the distribution open and names the uniform distribution as an example.
