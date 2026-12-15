---
type: paper
title: "Measuring the Effect of Training Data on Deep Learning Predictions via Randomized Experiments"
authors: [Jinkun Lin, Anqi Zhang, Mathias Lecuyer, Jinyang Li, Aurojit Panda, Siddhartha Sen]
year: 2022
venue: "Proceedings of the 39th International Conference on Machine Learning (ICML), PMLR 162, 13468-13504"
arxiv: "2206.10013"
summary: Defines the average marginal effect of a training point over random subsets, shows uniform subset sizes give the Shapley value, and estimates all effects by one LASSO regression under sparsity.
review: draft
---

## What it shows

> [!notation]
> - $N$ — the number of training points; the wiki's $n$. The source writes `N`.
> - $M$ — the number of subset models the estimator trains, one per row of its regression.
> - $c$ — the multiplier that sets $M$ from the sparsity: the experiments run $M = ck\log_2(N)$ subset models.
> - $Q$ — the query score: the utility of a training set is the query applied to the model trained on it; the source writes the utility as `U`.
> - $\mathcal{M}_S$ — the model trained on the subset $S$ of the training data.
> - $C$ — a constant the error bounds leave unspecified; it depends on the bound on the featurized columns of the design matrix and on the failure probability $\delta$.
> - $\delta$ — the failure probability of the bounds: they hold with probability at least $1-\delta$.
> - $\varepsilon$ — the target error of the Shapley-value estimates.

- The **average marginal effect** (AME) of a training point $n$ is the expected change in a query score when $n$ is added to a subset $S^n$ of the other training points drawn from a distribution over subsets (Section 2.2, Eq. (1)). Sampling the inclusion probability $p$ uniformly over $[0,1]$ makes the AME equal to the Shapley value (Proposition 2.1); the AME is a semivalue for any distribution over $p$ — it satisfies linearity, null player and symmetry but not efficiency (Section 2.3) — and the paper studies a discrete grid, a symmetric Beta and a truncated uniform distribution over $p$ as Shapley-value approximations (Section 3.2).
- Under the sparsity assumption that $k \ll N$ points have non-zero AME, one LASSO regression over $M$ subset models recovers all AMEs with $L_2$ error at most $C\sqrt{k\log(N)/M}$ with probability at least $1-\delta$ (Proposition 3.3), so $M = O(k\log N)$ subset models suffice. Under sparsity and monotonicity of the utility, the same estimator gives the Shapley values in $L_2$ error $\varepsilon$ with $M \geq C_1(\varepsilon,\delta)\,k\log N$ models (Corollary 3.7), improving on the previous $O(N\log\log N)$ rate.
- The paper states that measurements of the utility $Q(\mathcal{M}_S)$ are noisy because of the randomness in model training and so "can require multiple samples" (Section 2.1; the quote is from Section 3), but it does not study how many training runs per subset are needed: its error bounds count subset models, and it gives no analysis of averaging the training noise out within a subset.
- A knockoff design over the subset-model regression controls a relaxed false discovery rate when selecting proponents, under the assumption that neutral points are independent of the utility given the subset design (Section 4.1).
- Experiments on poisoned CIFAR-10 and its 20- and 50-poison variants, Poison Frogs, EMNIST, ImageNet and an Amazon-reviews trigger dataset report the precision and recall of the selected proponents at a fixed number of subset models $M = ck\log_2(N)$ per scenario (Table 2, Section 5.1); the precision-recall curves as $M$ grows are drawn for two image scenarios in the text (Fig. 4) and for all of them in the appendix (Fig. 13). On CIFAR-10-50 removing the selected images and retraining six times often leaves the predicted labels unchanged, which the authors attribute to the method's high precision (Appendix F.7).

## Limits

- The error bounds treat the subset sampling and the model training as the only sources of randomness counted; the noise from training randomness enters only through the utility values, and the paper does not quantify it or bound the number of runs needed to average it out.
- The sparsity assumption holds, in the paper's own account, for use cases such as corrupted-data detection and tail queries where few points matter (Section 3); it is an assumption about the quantity, not a property shown for general models.
- The smaller experiments train the subset models from scratch; the largest ones run only with warm-starting, which fine-tunes the main model on each subset instead of training a new one, and which the paper says changes the choice of the inclusion-probability grid to $p \leq 0.5$ (Appendix F.1, Section 5.1).