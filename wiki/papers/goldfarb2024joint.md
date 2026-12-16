---
type: paper
title: "The Joint Effect of Task Similarity and Overparameterization on Catastrophic Forgetting -- An Analytical Model"
authors: ["Daniel Goldfarb", "Itay Evron", "Nir Weinberger", "Daniel Soudry", "Paul Hand"]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2401.12617"
summary: Derives the exact worst-case expected forgetting of two-task continual linear regression when the second task is a random orthogonal rotation of the first in a random subspace, as a function of task similarity and overparameterization.
review: draft
---

## What it shows

- **Two tasks related by a random rotation.** The first task has an arbitrary data matrix $X$; the second has data matrix $XZ$, where $Z$ is a Haar-random orthogonal transformation that rotates a random $\rho$-dimensional subspace and leaves its orthogonal complement fixed (Section 2.1, Eq. (2.1)). The first task is realizable by a linear model, which makes the second realizable too (Assumption 1).
- **Sequential fit without replay.** Starting from zero, gradient descent on the squared loss of task $\tau=1$ and then task $\tau=2$ converges to the least-squares projection for each task in turn (Scheme 1 and Eqs. (3)–(4)); forgetting is the loss of task 1 after learning task 2 (Definition 2).
- **Task similarity and overparameterization.** With $\alpha = \rho/d$ as the fraction of the input dimension in the rotated subspace and $\beta = 1 - r/d$ as the overparameterization proxy for data of rank $r$, Theorem 3 gives the exact worst-case expected forgetting up to $O(1/d)$ as a cubic polynomial in $\beta$ with coefficients in $\alpha$; the source notes that the bound is attained when all nonzero singular values of $X$ are equal (Section 2.3). In the highly overparameterized limit $\beta \to 1$, the normalized forgetting is $\alpha^{2}(1-\alpha)^{2}$, largest at intermediate similarity $\alpha = 1/2$, while at the interpolation threshold $\beta = 0$ it is $2\alpha$, decreasing monotonically with similarity (Eqs. (2.3.1) and (6)).
- **Experiments.** On the average-case data model and on two-layer MLPs trained on partially permuted MNIST and EMNIST, the source reports the same interplay: a cap-shaped forgetting curve in permutation size for wide networks and a weaker dependence for narrow ones (Sections 2.4 and 3, Figures 4–7).

> [!notation]
> - $T$ — the number of tasks; the source writes `T`.
> - $\tau$ — a task index.
> - $Z$ — the Haar-random orthogonal transformation between the two tasks; the source writes `\mathbf{O}`.
> - $\rho$ — the dimension of the rotated subspace; the source writes `m`.
> - $r$ — the rank of the first task's data matrix; the source writes `d`.
> - $\alpha$ — the rotated-subspace fraction $\rho/d$; the source calls it task dissimilarity.
> - $\beta$ — the overparameterization proxy $1-r/d$.

## Limits

- The analysis covers two tasks ($T=2$) of linear regression with squared loss, with a random orthogonal transformation of arbitrary data and worst-case training error; the source states that extending the analysis to $T \ge 3$ tasks is an immediate challenge (Section 4.1).
- There is no replay, no memory budget, and no optimization over retained examples: the second task is learned directly on all of its data, and the result is a training loss rather than a generalization bound (Definition 2).
- The second task is a one-step random rotation of the first, not a slowly rotating latent subspace shared by a long task sequence; the source describes the model as an analytically tractable version of permutation tasks (Section 2.1).
- The proxy $\beta = 1-r/d$ for overparameterization is not network width; the neural experiments are empirical checks on permutation benchmarks (Sections 3 and 4.1).
