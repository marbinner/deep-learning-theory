---
type: paper
title: "Importance Tempering: Group Robustness for Overparameterized Models"
authors: [Yiping Lu, Wenlong Ji, Zachary Izzo, Lexing Ying]
year: 2022
venue: arXiv preprint
arxiv: "2209.08745"
summary: "Importance tempering puts a per-group temperature in the exponential loss: gradient flow then separates each group by its own margin, square-root-of-size temperatures minimize a worst-group bound, and benchmarks improve."
review: draft
---

> [!notation]
> - $g$ — one group, as in [[Groups given by label and spurious attribute]].
> - $\mathcal{C}$ — the complexity measure of the function class of Theorem 2.

## What it shows

- Defines importance tempering, the exponential loss with a per-group temperature multiplying the network output, written `f[g_i]` in the source and by the temperature symbol of [[Importance tempering]] on this wiki (Equation after Section 2.1), and proves that for a homogeneous model trained by gradient flow below loss $1/n$, every limit point of the normalized parameters is a KKT point of the minimum-norm separation problem with per-group margins the reciprocal of the temperature (Assumption 1, Theorem 1).
- Proves for two-layer 2-homogeneous networks that the worst-group classification error is bounded by the largest temperature times the square root of the complexity over the group size, with high probability when the temperatures sum to a constant, and that temperatures proportional to the square root of the group sizes minimize the bound (Theorem 2).
- In the unconstrained layer-peeled model with extreme imbalance, shows that the vanilla loss gives a minority collapse solution, that tempering the last-layer features gives the neural collapse simplex ETF, and that tempering the last-layer classifier gives the largest possible angles between the minority class means; experiments on CIFAR-10 and Fashion MNIST agree (Theorem 3, Table 1, Figure 3).
- On a parameterized generalization of the synthetic core–spurious Gaussian example of its reference [2], with the spurious feature noiseless (`\sigma_s = 0`) and `N \gg n` noise features, proves that with a suitable minority inverse temperature some member of the interpolating family that uses the core feature and has zero weight on the spurious one has norm no larger than every member of the family that uses the spurious feature (Theorem 4), and that importance tempering achieves strictly better than random worst-group error on the example where ERM and importance weighting have error larger than $2/3$ (Theorem 5, with Theorem 10 its formal version).
- Reports worst-group accuracies on label shift (CIFAR-10, Fashion MNIST at 1:10 and 1:100 imbalance) and on the spurious-correlation benchmarks CelebA, Waterbird and MultiNLI, comparable to or better than group DRO, with larger models helping only when tempering is used (Table 2, Figure 4).

## Limits

- The margin theorem (Theorem 1) is for homogeneous models, gradient flow, and loss below $1/n$; Theorems 2 and 3 are for two-layer 2-homogeneous networks and the unconstrained layer-peeled model; Theorems 4 and 5 are for linear separators of the synthetic Gaussian model, not for trained networks of any kind.
- The optimal temperature must be tuned: the source states that both its theory (Remark 5) and its experiments (Figure 6) show the importance tempering "should be tuned manually, rather than simply setting it to only depend on the imbalance ratio" (Section 4.2).
- The spurious-correlation theory covers one synthetic Gaussian model parameterized by five constants, a generalization of reference [2]'s example; the benchmark results are empirical.
- The paper considers classification only and leaves regression, automatic temperature selection and statistical skew to future work (Section 5).