---
type: paper
title: "PCA of high dimensional random walks with comparison to neural network training"
authors: [Joseph M. Antognini, Jascha Sohl-Dickstein]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1806.08805"
summary: Shows that PCA of a high-dimensional random walk or Ornstein-Uhlenbeck trajectory concentrates most variance in a few components, and that PCA-projected training trajectories of neural networks resemble those of random walks.
review: draft
---

## What it shows

- For a random walk in flat space in the limit of many steps and dimensions much larger than the number of steps, the explained variance ratio of the $k$-th PCA component is $6/(\pi^2 k^2)$; about 60% of variance is in the first component, 80% in the first two, 95% in the first 12 and 99% in the first 66 (Section 2.2, Eq. 12).

> [!notation]
> - $\alpha$ — the strength of the quadratic potential in the Ornstein-Uhlenbeck process of Section 3.2.
- The projection of the trajectory onto any subspace spanned by PCA components is a Lissajous curve; the results extend to a random walk with momentum and to an Ornstein-Uhlenbeck process, where in high dimensions the walk is trapped on a sphere of radius $1/\sqrt{\alpha(2-\alpha)}$ (Sections 2.3, 3.1 and 3.2).
- In a general quadratic potential, the PCA-projected trajectory is dominated by dimensions of smallest curvature, which behave like a random walk in flat space for long enough (Section 3.2.4).
- The distribution of PCA variances of a linear model trained on CIFAR-10 resembles an Ornstein-Uhlenbeck process, and that of a ResNet-50-v2 trained on ImageNet resembles a random walk with a large drift term; the paper concludes that PCA projections of the training trajectory of a large neural network qualitatively resemble those of a high-dimensional random walk (Sections 4 and 6).

## Limits

- The exact results are for random walks and Ornstein-Uhlenbeck processes; the comparison with neural networks is qualitative, on a linear model on CIFAR-10 and a ResNet-50-v2 on ImageNet without batch normalization, and the paper says there are important differences in noise statistics and finite trajectory length (Sections 4 and 6).
- The ResNet-50-v2 has about 25 million parameters, so PCA is performed after a random Gaussian projection to 30,000 dimensions rather than on the parameters directly (Section 4).
- The paper analyzes the variance of the trajectory, not the dimension needed to generalize, and does not give a test-error bound.
