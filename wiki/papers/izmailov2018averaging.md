---
type: paper
title: "Averaging Weights Leads to Wider Optima and Better Generalization"
authors: [Pavel Izmailov, Dmitrii Podoprikhin, Timur Garipov, Dmitry Vetrov, Andrew Gordon Wilson]
year: 2018
venue: "Conference on Uncertainty in Artificial Intelligence (UAI), 2018"
arxiv: "1803.05407"
doi: 10.48550/arXiv.1803.05407
summary: Shows that averaging the weights along the trajectory of stochastic gradient descent with a cyclical or constant learning rate generalizes better than conventional training and finds much flatter solutions than the endpoint of it.
review: draft
---

## What it shows

- Averaging the weights of the networks captured along the trajectory of stochastic gradient descent with a cyclical or constant learning rate — Stochastic Weight Averaging (SWA) — gives better test accuracy than the endpoint of conventional training on residual networks, PyramidNets, DenseNets and Shake-Shake networks on CIFAR-10, CIFAR-100 and ImageNet, with almost no computational overhead (Abstract, Section 3.2).
- The trajectory of stochastic gradient descent with a cyclical learning rate moves around a region of high-performing networks without ever reaching its centre; the averaged weight vector sits nearer the centre of that region than any single point of the trajectory (Sections 1 and 3.1).
- Along random rays from the two solutions, the training loss and test error of the SWA solution rise more slowly than those of the SGD solution, and the SWA solution has a slightly lower test error; the paper reads this as evidence that SWA converges to a wider solution (Section 3.4, Figures 4 and 5).
- SWA approximates Fast Geometric Ensembling with a single model: it averages the weights of the networks FGE would ensemble, rather than their predictions (Sections 3.2 and 3.5).

## Limits

- The claim that SWA finds flatter solutions is a comparison of loss and error curves along rays from the two solutions, on the architectures and datasets studied; the paper presents it as its own evidence for the conjecture of Keskar et al. (2017) and Hochreiter and Schmidhuber (1997) that the width of the optima is critically related to generalization, not as a theorem.
- The width comparison is qualitative: the paper does not give a sharpness measure of the two solutions. The paper reads the centred position of the average as part of its account of the gain — averaging "we find a more centred solution in a flatter region of the training loss" — and does not measure which of the two, being wider or being centred, produces the improvement (Sections 3.1 and 3.4).
- The batch-normalization correction of Section 3.2 is needed because the averaged weights were never seen together by the network; the paper reports it, and the correction matters for the accuracy numbers.