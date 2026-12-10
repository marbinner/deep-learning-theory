---
type: paper
title: "Measuring the Intrinsic Dimension of Objective Landscapes"
authors: [Chunyuan Li, Heerad Farkhoor, Rosanne Liu, Jason Yosinski]
year: 2018
venue: "International Conference on Learning Representations (ICLR 2018)"
arxiv: "1804.08838"
summary: Defines the intrinsic dimension of an objective landscape as the dimension of a random subspace in which training reaches most of the performance of direct training, and measures it for image classification and control tasks.
review: draft
---

## What it shows

- The intrinsic dimension of an objective landscape is the codimension of the set of solutions inside the parameter space, and is estimated by training in a random affine subspace whose dimension is increased until a solution appears (Section 2 and Section 2.1).
- A fully connected network of layer sizes 784–200–200–10 on MNIST has 199,210 parameters and an estimated intrinsic dimension of about 750, so a random subspace whose dimension is 0.4 percent of the parameter count reaches 90 percent of the validation accuracy of the directly trained network (Section 3.1).
- Across 20 fully connected networks on MNIST whose number of parameters varies by a factor of 24.1, the estimate varies by a factor of only 1.33 (Section 3.1, Figure 3).
- The estimate for LeNet on MNIST is 290 of 44,426 parameters, and for CIFAR-10 it is about 9k for a fully connected network, 2.9k for LeNet and 1k for a ResNet. On ImageNet the paper could not obtain a reliable estimate and reports only that it is above 500k (Section 3.2, Table 1).
- Training in a subspace also provides an upper bound on the minimum description length of a solution, and a way to compress a network (Section 3.1).

## Limits

- The estimate depends on the threshold chosen for a solution. The paper measures the dimension at which performance reaches 90 percent of a baseline, and says that the dimension at which it reaches 100 percent is much less stable (Section 2.2).
- Most of the measurements are on MNIST. The measurements in Figure 2 are one run each, while the sweep over widths and depths averages three runs at each subspace dimension and estimates variance from 50 bootstrap samples (Section S5.1).
- The subspace is a random linear subspace. The paper says that carefully constructed linear or non-linear subspaces might be more likely to contain solutions (Section 4).
- On ImageNet training had not given a reliable estimate, and the paper reports only that it is above 500k (Section 3.2).