---
type: open-problem
summary: "How many independent runs are needed to distinguish the effect of one training example from variation caused by initialization and minibatch order?"
home: "[[Open problems]]"
prerequisites: ["[[Influence functions and data attribution]]"]
status: open
review: draft
---

> [!open]
> For a training procedure whose runs differ only in their random seed, how many independent runs per training-set variant are needed so that a stated effect of one training example can be told apart from the variation the seed alone causes?

## The question

Fix a training example $i$, a test example $z$, an algorithm $\mathcal{A}$, a training set $S$ of $n$ examples and a number $t$ of independent runs of $\mathcal{A}$ per variant. The variants are: train on all of $S$, and train on $S$ without $i$. Write $Q_t(S)$ and $Q_t(S \setminus i)$ for the averages of the accuracy on $z$ over the $t$ runs of each variant. The **effect of the example** is $\Delta = Q_\infty(S) - Q_\infty(S \setminus i)$, the difference of the two run-averages as $t$ grows. The **seed variation** is the spread of one run's accuracy around its variant's mean.

The question is: as a function of the seed variation and of the size of $\Delta$, how large must $t$ be so that the sign of $\Delta$ can be decided from the runs, with a stated probability of error? Two answers to "decided" are natural and both are allowed: an interval for $\Delta$ that excludes zero, or a test whose error probability is stated. The question allows $t$ to grow with the seed variation; it asks for the relation, not for a single number.

> [!notation]
> - $z$ — the test example whose accuracy the effect is measured on; the same letter as in [[Subsampled influence values are estimated by a few training runs]], where it is the example the influence is measured on.
> - $\mathcal{A}$ — the training algorithm whose runs are counted; the same letter as in [[Subsampled influence values are estimated by a few training runs]], where it is the algorithm the influence values estimate.
> - $Q_t$ — the average over $t$ independent runs of the accuracy on $z$ of the models one variant of the training set produces.
> - $M$ — the number of subset models one run of the estimator trains, one per row of its regression.
> - $C$ — a constant the run-count bound leaves unspecified.

No paper states this question in this form. [[hammoudeh2024training]] (Section 4.1.2) state the obstacle and a cost for estimating one example's influence to a standard deviation $\sigma$, and [[feldman2020what]] (Lemma 2.1) give a bound for a related quantity estimated over random subsets; neither asks how many runs separate one example's effect from the seed variation, and no conjecture note states it either. What a precise statement would need, and no source fixes:

- **The comparison.** Retraining from a fresh initialization, continuing from a fitted checkpoint, and solving for an exact minimizer are three different comparisons; the seed question is about the first, and the papers mix the three.
- **The target.** The effect of an example on one test example, on the test set, or on a group of test examples are different quantities with different seed variances.
- **The decision rule.** An interval, a test with a stated error, or a ranking with a stated stability are three different answers to "decided".

```figure
id: seed-variation-versus-example-effect
title: An effect smaller than the seed variation is invisible to one run
about: A schematic of the question this page asks: two run-averages, one with the example and one without, each a mean of runs that vary with the seed. The left pair shows an effect larger than the seed spread, the right pair an effect smaller than it. The numbers are invented to show the picture, not measured.
frame: 0 .. 16 | 0 .. 6.5
line: (5.2, 0.8) (5.2, 5.6) | | grey
text: (2.6, 5.9) | effect larger than the spread
text: (10.6, 5.9) | effect smaller than the spread
box: (1.2, 3.4) (3.2, 4.9) | with $i$
box: (1.2, 1.4) (3.2, 2.9) | without $i$
box: (9.2, 3.4) (11.2, 4.9) | with $i$
box: (9.2, 2.4) (11.2, 3.9) | without $i$
arrow: (5.2, 4.15) (5.2, 2.15) | $\Delta$ | right
arrow: (12.6, 4.15) (12.6, 3.45) | | grey
text: (13.6, 3.8) | seed spread | grey left
```

## What is known

The definition of the quantity already fixes the seed. [[hammoudeh2024training]] define [[Pointwise training data influence]] with the model, the algorithm, the training set and the seed fixed and left out of the notation, and the same survey records that across repeated stochastic retrainings an example's influence "may vary – potentially substantially", that the LOO definition is premised on deterministic training, and that estimating one example's LOO influence within a standard deviation of $\sigma$ requires training $\Omega(1/\sigma^2)$ models, and the whole training set's $\Omega(n/\sigma^2)$ (Section 4.1.2). The survey's own prescription for stochastic training is to represent a retraining-based estimate as an expectation over random initializations and batch orderings and to average over repeated trainings (Remark 1 of Section 4), without saying how many repetitions suffice.

The cost of averaging runs is bounded for a related quantity. [[feldman2020what]] replace the full-data influence by the subsampled influence value, the expected influence when the algorithm trains on a random subset of size $m$ that contains the example, and bound the estimation error over $t$ runs:

![[Subsampled influence values are estimated by a few training runs]]

The bound controls the error of an estimator of the subsampled influence value, averaged over the subsets and over the runs of the algorithm. What it does not say is how many runs separate the effect of one example from the seed variation at a fixed subset size; that is this page's question, not a claim of the paper. The same paper measures the run-to-run consistency of its estimates: two independent runs of the same architecture on CIFAR-100 agree on the selected high-influence pairs away from a threshold, with an average difference in the estimates below $0.015$ and a drop in Jaccard similarity around threshold $0.1$ that the authors attribute to selection bias (Section 3.5, Figure 7).

The seed changes what a network learns. In the group-composition experiment of [[chughtai2023toy]], small MLPs and transformers trained on the same task with the same architecture learn different irreducible representations across seeds:

![[Group-composition networks share an algorithm but learn different representations]]

The seed-to-seed spread of an observable of a trained network is a computed quantity in its own right:

![[Variance of the order parameters over random initializations]]

For the influence *estimates*, the accuracy itself depends on the setting in ways a seed change does not capture: the rank correlation with retraining falls as the network gets deeper, and is low for ResNet-50 on MNIST and CIFAR-10 ([[basu2021influence]]; [[Influence estimates are fairly accurate in shallow networks and often erroneous in deep ones]]). At the scale of ImageNet the ground truth itself is noisy: [[basu2021influence]] report high variability among ground-truth estimates obtained by retraining, and suggest that further training of the original model changes test losses by amounts that can out-power the effect of a leave-one-out retraining (Section 5.4).

A measurement that averages over runs exists: [[hooker2019benchmark]] retrain a ResNet-50 from random initialization five times on each modified dataset and report the mean test accuracy (Section 4.2). Under remove-and-retrain the base attribution methods do no better than a random ranking:

![[Base attribution methods do no better than a random ranking under remove-and-retrain]]

The five runs are an average over seeds of the retrained model's accuracy, not an estimate of the seed variance of an attribution. This reading is the page's own: the paper reports the maximum variance across independent runs, per dataset and per estimator — $1.32\%$ on ImageNet, $0.12\%$ on Birdsnap and $1.52\%$ on Food 101, each at the estimator and removal fraction where it was largest (Section 4.3.2) — and not the spread of each estimator on each dataset.

None of the sources above states a run count that is tied to the seed variation of the quantity being measured. The $\Omega(1/\sigma^2)$ of the survey takes $\sigma$ as given; the lemma of [[feldman2020what]] bounds the error of an estimator of a subsampled value; the consistency measurements of Section 3.5 report agreement at one fixed budget of $2000$ trials without asking what budget agreement would need. This is the writer's reading of the eight papers, not a claim any one of them makes.

## What a solution would have to show

- **A run count tied to a measured variance.** A bound of the form $t \geq C\,\sigma^2/\Delta^2$, with $\sigma^2$ the seed variance of one run's accuracy at a fixed variant and $\Delta$ the effect to be resolved, in a setting where $\sigma^2$ can be measured: the bound is checkable only if the same experiment reports both $\sigma^2$ and the achieved error of the estimate. $C$ is a constant the bound leaves unspecified. A bound with an unmeasurable constant does not answer the question.
- **A decision, not only an estimate.** The answer must say what is decided from the $t$ runs: an interval for $\Delta$ that excludes zero, a test with a stated probability of error, or a ranking whose stability is stated. An estimate with a confidence interval that always contains zero decides nothing, and a method that abstains always makes no mistakes; the fraction of pairs decided must be reported alongside the error.
- **A separation from subset noise.** The runs of one variant differ in their seed; the variants differ in their training set. A solution must say how many runs per variant, and how the two sources of variation are told apart, since a single run of $S$ and a single run of $S \setminus i$ confound the effect of $i$ with the difference of the two runs' seeds.
- **An experiment that repeats.** On a stated model, dataset and algorithm, report the seed variance of the accuracy, the estimated effect, the number of runs, and the fraction of examples whose sign is decided; compare the decided signs with the signs measured by retraining at a larger budget. The remove-and-retrain benchmark of [[hooker2019benchmark]] is the template: it already averages five runs and reports the largest variance it saw, but not the spread of each estimator on each dataset.

## Approaches tried

- **Average over random subsets** ([[feldman2020what]]; the survey calls the method Downsampling, [[hammoudeh2024training]] Section 4.2). Train on $t$ random subsets of size $m$ and compare the accuracy on the subsets that contain the example with those that do not. This estimates the subsampled influence value with squared error at most $\frac{1}{pt} + \frac{1}{(1-p)t} + \frac{\exp(-pt/16)}{2}$ (Lemma 2.1), at $O(1/\sigma^2)$ runs for standard deviation $\sigma$ rather than the $O(n/\sigma^2)$ of full leave-one-out. It went as far as measuring what large networks memorize on MNIST, CIFAR-100 and ImageNet; the value it estimates is an expectation over subsets and runs together, and the paper asks nothing about the seed variation at a fixed subset: Section 3.5 compares two runs at one budget of $2000$ trials and reports their agreement, without asking what budget the agreement would need.
- **Estimate from one run by differentiation** ([[koh2017understanding]]; the estimate is the [[Influence function estimate of leave-one-out influence]]). Replace retraining by a derivative of the trained parameters, at the cost of assumptions the deep setting violates. It went as far as explaining misclassifications on MNIST and on a dog-versus-fish dataset drawn from ImageNet; the estimate reads one trained model, so it carries no run-averaging of its own, and the paper poses the influence of a subpopulation as an open question (Section 7). [[basu2021influence]] measured where the estimate fails: the correlation with retraining falls with depth and width, and at ImageNet scale the retraining ground truth itself is noisy (Sections 5.3 and 5.4).
- **Randomized experiments with regression** ([[lin2022measuring]]). Train $M$ subset models, featurize each point by its presence in each subset, and recover all average marginal effects by one LASSO regression, with $M = O(k \log n)$ under sparsity and false discovery control by knockoffs, where $k$ is the number of points with non-zero effect and $n$ the number of training points. It went as far as detecting poisoned points on CIFAR-10 and ImageNet with $O(k \log n)$ subset models, where the best previous Shapley-value estimator needed $O(n \log \log n)$ and could not run at the sizes used (Sections 1 and 5.1); the paper states that the utility of a subset model is noisy due to training randomness and "can require multiple samples", but its bounds count subset models, not runs per subset, and each subset model is trained once and then re-used across queries (Section 3, Algorithm 1). The run count per subset is left open, which is exactly this page's question.
- **Measure the seed spread of the observable** ([[bordelon2023dynamics]]). Compute the variance of a network's predictions and kernels over random initializations to leading order in the inverse width ([[Variance of the order parameters over random initializations]]). It went as far as showing that feature learning reduces the variance of the final tangent kernel and predictions and so improves the signal-to-noise ratio of the kernels; it measures the spread of predictions and kernels, not of an attribution, and its expansion is a computation at leading order, not a bound on the number of runs.