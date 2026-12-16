---
type: concept
summary: Minimizing the worst expected loss over a set of distributions around the training distribution, the dual tail and variance-regularization views, and the role of strong regularization in overparameterized networks.
home: "[[Generalization]]"
prerequisites: ["[[Distribution shift]]", "[[Empirical risk minimization]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Distributionally robust optimization minimizes a model's expected loss under the worst distribution in an ambiguity set, which turns worst-case risk into a tail penalty or a variance regularizer in several families, and in the three overparameterized-neural-network benchmarks of Sagawa et al. group DRO improves worst-group accuracy when coupled with a stronger-than-default $\ell_2$ penalty or early stopping.

> [!notation]
> - $P$ — the reference distribution from which the data are drawn.
> - $Q$ — a probability distribution in the ambiguity set.
> - $\mathcal{Q}$ — the ambiguity set of distributions considered possible.

**Distributionally robust optimization** (DRO) chooses a model to minimize its worst expected loss over an ambiguity set of probability distributions rather than its expected loss under one training distribution. It sits between [[Empirical risk minimization|empirical risk minimization]], which trusts the training distribution, and robust optimization, which takes a worst case over individual data points. The ambiguity sets studied on this page are built either from prior knowledge of groups whose mixture may shift, as in group DRO, or from a ball around a reference distribution in a divergence or kernel metric. The worst-case objective can put more weight on rare groups or hard examples, and its dual and asymptotic forms connect it to tail-risk penalties, variance regularization and Hilbert-norm penalties. Sagawa et al. study what group DRO buys once an overparameterized model can fit the training data perfectly.

## Intuition

Under a single distribution $P$, the expected loss $\mathbb{E}_P[\ell]$ averages all examples with their fixed probabilities. A DRO model instead lets an adversary choose any $Q$ in the ambiguity set $\mathcal{Q}$ and evaluates the loss under that $Q$. To make the expected loss large, the adversary moves probability mass toward the examples or regions where the loss is high, subject to the limit on how far $Q$ can be from the reference distribution. The model therefore pays attention to the worst parts of the data that the ambiguity set allows, rather than to the average.

The shape of the ambiguity set decides what "worst" means. In group DRO the set is all mixtures of known groups, so the adversary puts all its weight on the group with the largest expected loss and the worst-case risk is the maximum over groups. For a Cressie-Read divergence ball with exponent above one, the dual formulation turns the worst-case risk into a thresholded tail norm; for a small phi-divergence ball, the worst-case risk is approximately the mean plus the square root of the radius times the standard deviation. With a ball in maximum mean discrepancy, the adversary is bounded in a reproducing kernel Hilbert space, and the worst-case risk is bounded by the nominal risk plus the radius times the RKHS norm of the loss.

If the loss is continuous and convex in the parameters for every example, every distribution in the ambiguity set is supported on the data space, and the model class and ambiguity set are convex and compact, a saddle point exists: the worst-case minimizer is also the minimizer of the expected loss under a single worst distribution in the set, which can be read as importance weighting. Once the loss is nonconvex, as it is for a neural network, that equivalence can fail. And when an overparameterized network can drive the training loss to zero on every group, both the average and the worst-case training losses vanish; group DRO then has no reason to prefer a model with good worst-group test accuracy over one that fits the training groups through spurious correlations. The empirical finding on group DRO is that strong regularization, by preventing that perfect fit, is what lets the worst-case objective improve test performance on the worst group.

## The smallest model that shows it

The source's counterexample in which the robust objective and importance weighting come apart has two data points, one scalar parameter and a nonconvex loss.

![[Importance weighting fails for group DRO with a nonconvex loss]]

The example has no training algorithm and no generalization step: it compares the minimizer of the worst of two loss curves with all weighted averages of the same curves. In this one-dimensional model the worst-case minimizer has risk $0.6$, while every weighted average is minimized at one of the two points named in the counterexample and has worst-case risk $1.0$. The contrast with the convex case is the point: when the loss is convex in the parameters, a separating or minimax argument produces a worst distribution $Q^\star$ for which the robust minimizer is an ordinary minimizer. Nonconvexity breaks that argument, and the failure is not merely that the weights are hard to find: no choice of weights gives the robust solution.

The overparameterized experiments of [[sagawa2020distributionally]] concern the worst-case training objective itself. The ERM models nearly perfectly classify every training point and are therefore near-optimal for both the ERM and group DRO objectives; the group DRO models perform similarly, with near-perfect training accuracy and high average test accuracy but poor worst-group test accuracy. The paper attributes this gap to variation in the generalization gaps across groups rather than poor worst-case training performance, and calls for a deeper analysis of average versus worst-case generalization in the overparameterized regime.

## Formal statement

The general definition makes the ambiguity set part of the optimization problem.

![[Distributionally robust optimization (definition)]]

The group-shift version restricts the ambiguity set to mixtures of known groups, which makes the worst-case risk a maximum over groups.

![[Group DRO (definition)]]

The ambiguity set can instead be a ball around a reference distribution in a metric between distributions. Three families used in this wiki are maximum mean discrepancy, Cressie-Read divergence and general phi-divergence balls.

![[Maximum mean discrepancy]]

![[Cressie-Read divergence]]

![[Phi-divergence ambiguity set]]

The theoretical results below separate into two kinds: a structural result about convex DRO and importance weighting, and bounds or identities that rewrite the worst-case risk as a regularizer or a tail risk.

![[Convex group DRO is equivalent to importance weighting]]

![[MMD-robust risk is at most the nominal risk plus the radius times the RKHS norm of the loss]]

![[Cressie-Read robust risk is a tail-norm penalty above a threshold]]

![[Phi-divergence robustification equals variance regularization to leading order]]

## Evidence and limits

The main empirical evidence in deep learning is the study of group DRO on overparameterized networks by [[sagawa2020distributionally]].

![[Strong regularization is needed for group DRO to improve worst-group accuracy]]

The study trains ResNet-50 on Waterbirds and CelebA and BERT on MultiNLI, with default regularization and then with a stronger $\ell_2$ penalty or early stopping. With default settings both ERM and group DRO attain near-perfect training accuracy on every group, so both have near-zero worst-group training loss, and both have poor worst-group test accuracy. With strong regularization the models no longer fit the training data perfectly; group DRO then achieves much higher worst-group test accuracy than ERM while keeping average test accuracy high, with improvements of 10 to 40 percentage points. The gain from a strong $\ell_2$ penalty appeared for the image models and not for BERT on MultiNLI, whereas early stopping improved all three.

The empirical statement has several limits. It studies three benchmarks (Waterbirds, CelebA and MultiNLI), two model families, known group labels and the hyperparameter grids of the paper. The source does not prove why strong regularization helps: its convex analysis applies to convex losses, and its convergence guarantee applies to Algorithm 1 under a convex loss, while the neural networks in the experiment have nonconvex losses and are trained with minibatches and momentum. The groups are known during training and are used to define the worst-case training objective; the test groups are not available to the model. The paper concludes that regularization controls the generalization gap for each group in its experiments (Section 3.2).

The theoretical results on this page have limits of their own. The convex equivalence needs the loss to be continuous and convex in the parameters for every example, every distribution in the ambiguity set to be supported on the data space, and the model class and ambiguity set to be convex and compact; the counterexample shows that the conclusion can fail without convexity. The MMD bound is an upper bound obtained by relaxing distributions to mean embeddings in the Hilbert ball, and it applies only when the loss lies in the RKHS. The Cressie-Read tail identity holds for a divergence ball around a fixed reference distribution and does not require convexity in the model, but it is an identity for the fixed loss of a given model rather than a statement about optimization. The phi-divergence variance expansion is local in the radius, requires the entropy function to be twice continuously differentiable on a neighborhood of 1 with value and first derivative zero there and second derivative two, and an almost-surely bounded loss, and does not cover large radii or finite-sample fluctuations. Sagawa et al. evaluate group DRO empirically on ResNet-50 and BERT on three group-shift benchmarks (Section 3).

## Relation to other ideas

DRO is a way to formalize robustness to [[Distribution shift]] and to [[Out-of-distribution generalization|out-of-distribution generalization]]. Instead of assuming that the test distribution is the training distribution, it specifies a set of distributions under which the model must perform well. The choice of the set is the modeling decision: a group-mixture set encodes which subpopulations may change in frequency, a divergence ball encodes local perturbations of the distribution, and a Wasserstein or MMD ball encodes perturbations in a geometry on the data or in a feature space. [[Wasserstein distance]] appears, for example, in the comparison of balls whose members can move mass to new points, unlike divergence balls around an empirical distribution, whose support is contained in that of the empirical distribution.

In the convex setting DRO is closely related to importance weighting: [[Convex group DRO is equivalent to importance weighting]] says that a worst-case minimizer is a minimizer of a weighted expected loss for some distribution in the ambiguity set. The converse need not hold, as [[Importance weighting fails for group DRO with a nonconvex loss]] shows. The dual forms connect DRO to tail-risk measures and to regularizers: the Cressie-Read case is a thresholded tail norm, the small-radius phi-divergence case is mean-plus-standard-deviation, and the MMD case is a Hilbert norm of the loss. It also connects to kernel methods through [[Kernel ridge regression (definition)]] and the RKHS bound. The variance term is related to [[Chi-squared divergence]] through the Cressie-Read family, whose $k=2$ member is the scaled chi-squared divergence.

The overparameterized part of the story connects to [[Overparameterization]] and to the broader question of why explicit regularization matters for generalization. The group DRO experiment uses [[Early stopping of an iterative algorithm]] and an $\ell_2$ penalty ([[L2 regularization (definition)]]) to control the fit; both are standard regularization methods, but here they are what allows the worst-case objective to change which solution is chosen.

> [!open]
> How to choose the ambiguity set and its radius from data, and why strong regularization is necessary for group DRO to improve worst-group accuracy in overparameterized networks, are not settled by the results on this page. The empirical finding shows that the answer depends on the architecture, the benchmark and the regularization method; the theoretical results explain the convex, kernel and small-radius divergence cases rather than the trained deep network.
