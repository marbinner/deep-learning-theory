---
type: paper
title: "An Analytical Characterization of Sloppiness in Neural Networks: Insights from Linear Models"
authors: [Jialin Mao, Itay Griniasty, Yan Sun, Mark K. Transtrum, James P. Sethna, Pratik Chaudhari]
year: 2026
venue: "Physical Review E 113, 015306"
arxiv: "2505.08915"
doi: "10.1103/fs4g-9nsz"
summary: "Bounds how fast the PCA eigenvalues of the training runs of linear models fall, by the condition number of the data, the scale of the initial weights and the number of steps of gradient descent."
review: draft
---

## What it shows

Earlier experiments found that the predictions of many different networks, followed during training, lie near a space of few dimensions. The paper derives this for linear regression with fewer examples than weights. The weights start at random Gaussian values and move by gradient descent with a small constant learning rate. The targets come from a random linear model without noise. After each step the model has one residual, prediction minus target, for each example. The object of study is the covariance matrix of these vectors of residuals, over all steps of a run and over infinitely many random starts. If its eigenvalues fall fast, the runs lie near a space of few dimensions.

- The covariance matrix is the sum of a part from the initial weights and a part from the targets, minus a matrix of rank one (Eq. 5).
- The eigenvalues of the part from the targets fall at least exponentially, with $\mu_{1+2k}\le4\mu_1\exp\bigl(-\pi^2k/\log(8\kappa-4)\bigr)$ for every $k$ (Lemma 1). The bound does not depend on the number of steps. The proof takes it from bounds of [[beckermann2017singular|Beckermann and Townsend]] on the singular values of matrices with displacement structure (Appendix).
- The eigenvalues of the part from the initial weights are given in closed form (Eq. 9). Those in the tail grow with the number of steps.
- Lemma 3 combines the two parts. The targets set the largest eigenvalues and the initial weights set the tail.
- For kernel matrices with exponentially falling eigenvalues, the authors compute how many dimensions hold 95% of the variance. If the initial weights are small compared with the true weights, few dimensions are enough for most numbers of steps (Fig. 8).
- The analysis extends to weight decay, to kernel machines, and to stochastic gradient descent when its noise is modelled as Gaussian (Section III).

> [!notation]
> - $\mu_k$ — eigenvalue number $k$ of the part of the covariance matrix that comes from the targets, in decreasing order.
> - $\kappa$ — the condition number of the kernel matrix of the training inputs, its largest eigenvalue divided by its smallest. The matrix is assumed to have full rank.
> - $c$ — the rate at which the eigenvalues of the kernel matrix fall in the examples of the paper, where eigenvalue number $i$ is $\exp(-c(i-1))$.

## Limits

- The bounds hold for models that are linear in their weights, or for kernel machines, with the squared loss. The residual is then multiplied by the same matrix at every step. For deep networks the paper has an experiment (Fig. 1). For deep linear networks it conjectures that their runs need at least as many dimensions as those of the linear model (Section II C).
- Lemma 1 is about one part of the covariance matrix and not about all of it. A tail from the initial weights remains.
- The bounds are on variances, which are averages over steps and starts. The paper does not bound the distance of each single point of a run from a subspace.
- The rate depends on the data. With the eigenvalues that the paper assumes, $\log\kappa=c(n-1)$, so the bound gets weaker as the number of examples grows.
- The authors call Lemma 1 a loose bound. In their experiments the eigenvalues fall about twice as fast (Section II C).
- In the preprint, the term of Lemma 3 for the initial weights lacks the factor $n$ that Eq. (10) has.

This note describes the second version of the preprint, of November 2025. The published paper has the title "Analytical characterization of sloppiness in neural networks: Insights from linear models" and was not compared with it.
