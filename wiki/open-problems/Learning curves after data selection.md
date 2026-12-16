---
type: open-problem
summary: "When can selecting examples with a smaller model improve the exponent of a larger model's learning curve after counting the cost of selection?"
home: "[[Open problems]]"
prerequisites: ["[[Data pruning and scaling laws]]", "[[Neural scaling laws]]"]
status: open
review: draft
---

> [!open]
> Under what conditions does a subset of a large training corpus, selected once with a model smaller than the one to be trained on it, make the test error of the larger model fall as a power law in the number of retained examples with a strictly better exponent — and strictly better after the compute of selection is charged to the same budget as the compute of training?

## The question

No source states this question as a conjecture, so this page writes none. The pieces of a precise statement exist one by one, but no source assembles them. [[sorscher2022beyond]] ask "When and why is successful data pruning possible? [...] Can such strategies beat power law scaling?" (Section 1), and their theory and experiments answer for one model trained on the subset it prunes for itself: the test error of a perceptron, and of a ResNet trained on CIFAR-10 or SVHN, falls faster than a power law in the number of retained examples when the score that ranks the examples ranks them well and the retained fraction falls as the initial data grow. The selection there is done by a probe of the same family as the trained model, and the compute of scoring is not part of the comparison: the paper reports the accuracy of the trained model against the number of iterations it is given, and its appendix on training duration varies, in one experiment — a ResNet-50 on ImageNet pruned to 80 per cent with its self-supervised prototype metric — the number of training iterations between matched epochs and matched iterations, reporting that training the pruned set longer improves performance slightly and that a matched-iterations factor of around 0.4–0.6 may already be sufficient to reap the full benefit (Appendix J, Table 4).

Two further sources mark the ends of the question without filling it. [[ayed2023data]] prove that no score-based pruning algorithm with an adapted score is consistent for a rich model class, and leave open whether a calibrated score can let pruning beat the power law at all: "Whether calibration protocols can allow data pruning algorithms to beat the power law scaling remains however an open question" (Section 5.2); their accounting of cost counts only the pruning time against training time, and only for one-shot scores — for GraNd and Uncertainty pruning the pruning time is typically less than one epoch of training, while for DeepFool it might be comparable to ten epochs (Section 7.4). [[xie2023data]] select pretraining data for language models with a cheap feature-space method — 100M documents from The Pile in 4.5 hours on one CPU node — and measure downstream accuracy at a fixed number of training tokens, never the exponent of a learning curve in the number of retained examples, and never a second, larger model trained on the selection.

What is missing for a precise statement is three things, and each is a choice a solution would have to fix. A common budget accounting that charges the compute of selecting — the forward passes, gradients or feature extractions the score needs over the whole corpus — together with the compute of training on the retained subset, so that "better" means better at equal total compute and not at equal retained examples. A hierarchy of model sizes in which the model that computes the selection is smaller than the model trained on it, with the score's dependence on the scoring model stated: the theory of [[sorscher2022beyond]] ties the floor on the prunable fraction to the angle between probe and teacher, so a smaller probe prunes less unless the target is known to be simpler. And a transfer claim: that a ranking computed by the smaller model still ranks the examples well for the larger model's learning — whether the ranking is a property of the examples or of the model that computed it.

## What is known

The results below are organized into four families: the theory of when pruning beats a power law and what limits it, the observations of the effect on trained networks, the limits that hold for every score-based selection, and the selection of pretraining data for language models, where the endpoint is accuracy at a fixed budget rather than an exponent. [[Data pruning and scaling laws]] tells the first three families together; this page adds the fourth and the cost accounting.

**The theory, in one solvable model.** In the teacher-student perceptron with isotropic Gaussian inputs, margin pruning by a probe that matches the teacher, and a retained fraction that falls as the initial data grow, the test error of the maximum-margin classifier on the retained set falls at least exponentially in the number of retained examples:

![[Pareto-optimal data pruning beats power-law scaling in the perceptron]]

The theory names a switch of strategy with the amount of data and, when the score is imperfect, a floor on how far the data can be pruned. An imperfect score sets, in the limit of a large initial dataset, a smallest fraction of the data that pruning can keep, and that fraction grows with the angle between the probe and the teacher:

![[An imperfect pruning score sets a floor on how far the data can be pruned]]

And which examples to keep changes with the amount of data: with little of it keep the easy, with much of it keep the hard:

![[The best pruning strategy changes with the amount of available data]]

At a fixed retained fraction the power law returns with the exponent of random pruning; the exponential frontier is the lower envelope over all fractions, bought with a larger initial dataset. The model that computes the score in this theory is a probe of the same family as the trained model and trained for far fewer epochs; the paper varies the quality of that probe, but not its family or its size against the trained model.

**The effect on trained networks.** On ResNets trained from scratch on CIFAR-10, SVHN and ImageNet, the test error against the retained-set size falls faster than the power law fitted to the full dataset at large initial datasets and aggressive pruning:

![[Data pruning beats power-law scaling on ResNets trained on CIFAR-10, SVHN and ImageNet]]

In the one experiment its appendix reports, training a ResNet-50 on ImageNet pruned to 80 per cent with its self-supervised prototype metric, training the pruned set for more iterations improves the top-5 accuracy slightly, and a matched-iterations factor of around 0.4–0.6 may already be sufficient to reap the full benefit ([[sorscher2022beyond]], Appendix J and Table 4; no result note states it). The paper's own numbers move along one axis, from matched epochs to matched iterations, in this single ImageNet experiment, so the gain it reports is a number on that axis.

The negative side of the same regime is at high compression, where score-based selection can fall below a random subset of the same size:

![[Score-based pruning is worse than random pruning at high compression]]

The theory makes the quality of the score the condition of the exponential regime, and the paper's ImageNet benchmark looks for scores good enough at scale:

![[Few supervised pruning metrics keep ImageNet accuracy at 80 per cent of the data]]

**The limits that hold for every score.** For binary classification with a model class rich enough to approximate any continuous function, and any score-based selection whose score is adapted to the data, there are hyperparameters at which the coreset loss does not converge to the risk on the full distribution:

![[No score-based pruning algorithm is consistent for a rich model class]]

The theorem is asymptotic in the number of examples and says nothing about accuracy at a finite size, but it rules out the strongest form of the guarantee a selection could give: that the coreset represents the data for every model in a rich class. This page reads the theorems as leaving the exponent at finite size open; a solution on this page's question cannot ask for consistency, and must ask for the exponent, at finite size, under a budget.

**Selection for language models: endpoints, not exponents.** For continued pretraining, at an equal number of training tokens for every method, and for general-domain training, at a fixed number of pretraining steps, selection is measured at the accuracy endpoint:

![[Selection by distribution matching beats manual curation at equal compute]]

![[Matching a target's n-gram distribution predicts downstream accuracy across selection methods]]

Both are results about which examples to keep at one model size, and neither measures a learning curve. [[xie2023data]] reports the selection time separately — 4.5 hours on a 96-core CPU node for 100M documents, run with the target of one downstream dataset (Section 4) — and equalises only the training tokens in its comparison (Section 5); the paper reports no training cost for the models of Section 5, so the two cannot be compared from it.

The cost accounting that does exist on the pruning side is [[ayed2023data]]'s: for one-shot scores computed from gradients or outputs of an early training run, the pruning time is less than one epoch of training, while for a perturbation-based score such as DeepFool it might be comparable to ten epochs of training (Section 7.4). No source measures an exponent under a single budget that charges selection and training together; [[sorscher2022beyond]] sketch the amortisation of the pruning cost over many downstream models without measuring it (Section 7).

## What a solution would have to show

A positive answer would fix: a data distribution and a target; a family of scoring models and a family of trained models, with the scorer's size strictly below the trained model's; a budget of compute charged for both the selection over the whole corpus and the training on the retained subset; and a class of selection rules. This page asks a solution to show, at several initial dataset sizes, that the test error of the larger model trained on the retained subset falls as a power law in the number of retained examples with an exponent strictly better than the exponent of the same model trained on an equal-compute random subset — better after the selection compute is charged, not before — and that the ranking the smaller model computes transfers: the floor on the prunable fraction that [[An imperfect pruning score sets a floor on how far the data can be pruned]] ties to the angle between probe and teacher must not exclude the regime, which means either a score whose quality is measured against the larger model's ranking or a target simple enough that the smaller model's ranking is close.

A negative answer would give a setting — a target, a pair of model sizes, a budget — in which no selection rule beats the random-subset exponent after the selection compute is charged. This page reads the known limits as pointing at where such a setting lives: [[No score-based pruning algorithm is consistent for a rich model class]] rules out the consistency version of a positive answer, so a negative answer would have to be about the exponent at finite size, where the consistency theorems say nothing. [[Score-based pruning is worse than random pruning at high compression]] shows score-based selection falling below random at high compression on two architectures, ResNet-18 on CIFAR-10 and ResNet-34 on CIFAR-100, and without charging the selection against a training budget. And the training-duration result — the gain of longer training on a pruned set saturating below the full training time — is the paper's own statement that the tradeoff between accuracy and training time on pruned data is "important to consider in evaluating potential gains due to data pruning" ([[sorscher2022beyond]], Section 7, Appendix J).

Between the two answers lies the case [[ayed2023data]] leave open for a 3-layer MLP on synthetic data: whether a calibrated score can let data pruning beat the power law scaling at all. Whether calibration survives the move to a smaller scoring model and a charged budget is not stated by any source on this page.

## Approaches tried

**Margin and difficulty scores from a probe of the trained model.** [[sorscher2022beyond]] score every example by its margin under a probe trained briefly on the data and keep the small-margin examples; the theory says that with scarce data keeping the large-margin examples is better instead, and a ResNet-18 on CIFAR-10 under an EL2N score shows the same switch (Figure 1D). It reaches exponential decay in the perceptron and better-than-power-law scaling of the test error on CIFAR-10 and SVHN and of the top-5 error on ImageNet, and stops at the score-quality floor: the probe is of the same family as the trained model, the scores need labels or the trained model's own gradients, and at ImageNet scale only a few of the eight supervised metrics match the accuracy of the full dataset at 80 per cent of the data, though most still beat a random subset of the same size.

**Self-supervised and unsupervised scores.** The same paper's prototype metric needs no labels and scales to ImageNet, and [[ayed2023data]] find that a high-quality score function is required at high compression, and propose a calibration protocol that wraps around any score-based algorithm. No source measures a score's ranking against a larger model's learning curve.

**Distribution matching in feature space.** [[xie2023data]] select by importance resampling to match a target distribution in hashed n-gram features: the selection is one pass of counting, 100M documents in 4.5 hours on a CPU node, and the KL reduction of the selection predicts downstream accuracy across eight selection methods at a Pearson correlation of 0.82. It stops at endpoints: accuracy at one model size and one training budget, never an exponent, and the target distribution is a heuristic for general-domain models.

**Calibration and randomization.** [[ayed2023data]] show that a calibrated score restores consistency on linear data where an uncalibrated one fails, and leave open whether calibration lets pruning beat the power law; the open question on this page is that question with a charged budget and a smaller scorer attached.

**Charging the selection against training.** No source does this end to end. [[ayed2023data]] compare pruning time to training time for one-shot scores (Section 7.4); [[sorscher2022beyond]] vary the number of training iterations between matched epochs and matched iterations in one ImageNet experiment and report accuracy (Appendix J); [[xie2023data]] equalize training tokens and report the selection's wall-clock time separately. A single budget that charges selection and training together, and an exponent measured under it, appears in none of them, which is the gap this page names.