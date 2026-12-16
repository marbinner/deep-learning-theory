---
type: paper
title: "Distributionally Robust Neural Networks for Group Shifts: On the Importance of Regularization for Worst-Case Generalization"
authors: [Shiori Sagawa, Pang Wei Koh, Tatsunori B. Hashimoto, Percy Liang]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1911.08731"
summary: Studies group DRO on overparameterized networks and finds that on three group-shift benchmarks it improves worst-group accuracy when coupled with strong regularization such as a large l2 penalty or early stopping.
review: draft
---

## What it shows

- Defines group DRO: the training distribution is a mixture of known groups, the ambiguity set is the set of all mixtures of the groups, and the worst-case risk is the maximum expected loss over the groups. It studies a plug-in estimator that minimizes the maximum empirical group loss (Section 2, Equations (2)-(4)).
- Observes that ResNet-50 on Waterbirds and CelebA and BERT-base-uncased on MultiNLI attain near-perfect training accuracy under both ERM and group DRO with default regularization, so both have near-zero worst-group training loss, yet group DRO has poor worst-group test accuracy and gives no improvement over ERM (Section 3.1, Table 1 and Figure 2).
- Reports that strong regularization makes group DRO improve worst-group test accuracy while keeping average test accuracy high: strong `ell_2` penalties give worst-group test accuracy 84.6% against 21.3% for ERM on Waterbirds and 86.7% against 37.8% on CelebA, while early stopping gives 86.0% against 6.7% on Waterbirds, 88.3% against 25.0% on CelebA and 77.7% against 66.0% on MultiNLI (Section 3.2, Table 1). Strong `ell_2` penalties did not help BERT on MultiNLI.
- Proves that when the loss is continuous and convex in the parameters and the model family and ambiguity set are convex and compact, a minimizer of the worst-case risk minimizes the expected loss under some distribution in the ambiguity set, so in the convex setting DRO is equivalent to importance weighting (Proposition 1, Appendix A.1).
- Gives a two-point counterexample with a nonconvex loss in which the worst-case minimizer, with worst-case risk 0.6, is not the minimizer of any weighted average of the two losses, whose worst-case risk is 1.0 (Counterexample 1, Figure 4).
- Introduces an online stochastic algorithm that interleaves stochastic gradient descent on the parameters with exponentiated gradient ascent on the group weights, sampling one group and one example from it at each iteration, and proves an `O(1/sqrt(T))` expected convergence rate for the average iterate after `T` iterations when the loss is non-negative, convex, `B_nabla`-Lipschitz continuous and bounded by `B_ell` for all examples, and `||theta||_2 <= B_Theta` for all `theta` in a convex set `Theta subset R^d`, with expectation over the algorithm's randomness (Algorithm 1 and Proposition 2).

## Limits

- The empirical finding covers three group-shift benchmarks, two model families and the hyperparameter grids of the paper; it is not a theorem that strong regularization makes every group DRO model generalize. The benefit of strong `ell_2` regularization varied by dataset and did not appear for BERT on MultiNLI.
- The group label is known for every training example, and the groups are chosen from prior knowledge of the spurious attribute (Section 2 and Section 2.1). The test groups are formed by breaking the correlation between the spuriously correlated attribute and the label, so the uncertainty set is a group-shift model and not an arbitrary distribution shift.
- The paper studies the standard finite-dimensional group DRO objective over mixtures of the observed groups, not all distributions within a divergence ball. Its analysis of convexity and convergence does not explain the overparameterized empirical results theoretically; the authors call for deeper analysis of average versus worst-case generalization in the overparameterized regime (Section 7, Discussion).
- The optimization guarantee is for Algorithm 1 with a non-negative, convex, Lipschitz and bounded loss and a bounded convex parameter set, with expectation over the algorithm's randomness. The experiments' neural networks have nonconvex losses and use minibatches and a momentum term for the parameter updates, which are not covered by the guarantee.
