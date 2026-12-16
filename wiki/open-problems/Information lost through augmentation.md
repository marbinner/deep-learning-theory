---
type: open-problem
summary: "Which downstream labels become impossible to predict from a contrastive representation when an augmentation sometimes changes the class?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When an augmentation distribution sometimes changes the class of a downstream task, which downstream labels are impossible to predict from a contrastive representation trained with that augmentation — in the sense that no predictor seeing only the learned representation can beat chance, for every encoder that minimizes the contrastive objective in a stated hypothesis class?

Contrastive learning asks two augmented views of the same input to receive the same representation. When an augmentation preserves the label of a downstream task, that agreement costs nothing on the task. When it sometimes changes the label, agreement can pull views that the task must distinguish toward the same representation, and information about the original label can be lost. The question is how far that loss extends: which labels are lost, under which augmentations and encoder classes, and how a loss that is visible in the augmentation distribution can be told apart from a loss caused by a particular architecture, optimization procedure or finite sample.

```figure
id: augmentation-changes-class
title: An augmentation that crosses the class boundary makes views of one input inconsistent with its label
about: A schematic of two classes separated by a boundary, with an original input in each class and augmented views drawn from it; one augmentation maps an input across the boundary, which is the disagreement measured by augmentation inconsistency and illustrated by the empirical rotation result.
frame: 0 .. 10 | 0 .. 6
box: (0.5, 0.7) (4.7, 5.3) | class +1 | grey
box: (5.3, 0.7) (9.5, 5.3) | class -1 | grey
dot: (1.9, 4.2) | input | above
dot: (8.1, 4.2) | input | above
arrow: (1.9, 4.2) (3.2, 2.0) | view | right
dot: (3.2, 2.0) | preserved view | right
arrow: (1.9, 4.2) (6.8, 2.0) | changes class | above
dot: (6.8, 2.0) | changed view | below
arrow: (8.1, 4.2) (8.6, 1.9) | view | left
dot: (8.6, 1.9) | view | right
```

The diagram illustrates [[Augmentation inconsistency]]: an augmentation distribution can send an input from one class across the boundary into a view indistinguishable from the other class, so a labeling of augmentations has positive inconsistency. [[Rotation augmentation reduces rotation classification accuracy]] observes a related loss of a rotation-sensitive label when rotation is added to the contrastive augmentations.

## The question

Fix a distribution of original inputs and labels, an augmentation kernel that specifies the distribution of views of each input, a contrastive objective, and a class of encoders from augmented views to a representation space. A downstream label is **predictable** from a trained representation when some predictor that sees only the representation has risk close to the best risk achievable from the original input; it is **impossible** when the best predictor on every representation in the stated class has risk bounded away from that benchmark — at its strongest, no better than chance.

![[Augmentation inconsistency]]

The definition makes precise one way an augmentation can fail to preserve a task: a labeling of augmented views can disagree with the labels of the original inputs on a positive fraction of views. If a labeling agrees on every augmented view, the augmentation is consistent with that labeling; if the fraction is positive, some views carry a different class from the one the original input was given.

No paper states this question as a precise conjecture. What is missing for a precise statement is a single necessary and sufficient condition, on a specified augmentation distribution and encoder class, for a downstream label to be unpredictable from a contrastive representation; the results reviewed here give sufficient conditions for low downstream error, partial decompositions of the error, and empirical examples of harm, but not a characterization of the labels that are impossible. Two distinctions must be kept apart in any such statement. First, an information-theoretic obstruction is a property of the augmentation kernel: if different original labels produce indistinguishable distributions of views, no encoder can recover the label from one view. Second, an optimization and architecture obstruction is a property of the encoder class and of the minimizer reached: even when the augmented views still identify the original input, a particular representation or a particular function class may discard the label, as [[With disjoint augmentations a representation can have low contrastive loss and chance downstream accuracy]] shows for disjoint augmentations (Lemma 4.1 of [[saunshi2022understanding]]); for approximately disjoint augmentations Lemma 4.4 shows only that the spectral guarantee becomes vacuous.

## What is known

The formal results mostly bound downstream error from above, under conditions that make the augmentation preserve enough of the original label. The first group assumes that the original label is recoverable from a single augmented view with a small error and bounds the error of a population minimizer of the spectral contrastive loss.

![[Population spectral contrastive loss]]

![[Labels are recoverable from augmentations]]

![[Expressivity of the hypothesis class for spectral contrastive loss]]

![[Spectral contrastive error scales with augmentation label error]]

The bound separates two effects. The label-recovery error measures how often an augmented view does not determine the original class; the spectral gap of the augmentation graph measures how well the graph can be cut into class regions. When augmentations of different classes are disconnected, the recovery error is zero and the theorem guarantees exact recovery; when an augmentation changes the class on a positive fraction of views, the error term grows with that fraction. The bound is still an upper bound on a linear probe of one population minimizer: it does not say that every minimizer or every nonlinear predictor fails, and it becomes vacuous when the spectral gap degenerates, as happens for approximately disjoint augmentations ([[With disjoint augmentations a representation can have low contrastive loss and chance downstream accuracy]], and Lemma 4.4 of [[saunshi2022understanding]]).

A second formulation makes the dependence on the representation class explicit. Instead of bounding transfer using only the contrastive loss, it fixes features of augmented views and bounds the downstream error of any representation linear in those features by the smallest augmentation inconsistency plus the regression error of the features and the spectral sub-optimality of the representation.

![[Representations linear in fixed features]]

![[Function-class-dependent transfer bound with augmentation inconsistency]]

This result isolates the part of the error caused by augmentation inconsistency from the part caused by a feature class that cannot express the labeling of augmentations or by a representation that does not attain the contrastive optimum. The inconsistency is minimized over all binary labelings of augmentations, so it is at most the label-recovery error of the best classifier from an augmentation, but the bound is still a population bound for linear-in-fixed-features representations and a linear downstream probe. Its companion lemmas show why a bound that depends only on the contrastive loss and the augmentation distributions cannot avoid the disjointness pathology: low contrastive loss can coexist with chance downstream accuracy.

A third line starts from the task rather than from a recoverability assumption. For an information-theoretic view of contrastive learning, the optimal representation of a task is the minimal sufficient statistic of the input with respect to the task label; the views that lead to it share the least information while retaining all task information.

![[Optimal representation of a task]]

![[Minimal sufficient view encoder]]

![[Views contain all task information]]

![[InfoMin views preserve task information while minimizing mutual information]]

The InfoMin principle characterizes the optimal views when the downstream task is known and when the views already retain all its information. Its missing-information regime describes what happens when the views share less information than the task requires; an augmentation that discards a task-relevant factor places the views in that regime and lowers downstream performance. Proposition 3.1 assumes minimal sufficient encoders, and the source notes that without a fully-labeled training set specifying the downstream task, evaluating how much task-relevant information the views contain at training time is challenging (Section 3.2 of [[tian2020what]]).

A fourth result takes a target function and measures how far it is from being invariant across positive pairs. When the target's discrepancy between two views of the same input is small, the top eigenfunctions of the positive-pair kernel form an approximately optimal basis and a constrained linear predictor has excess risk bounded by a sampling term, an approximation term and a term from the discrepancy.

![[Approximate view-invariance of the target]]

![[Kernel PCA representation has excess risk bounded by augmentation discrepancy]]

Here the approximation error from truncating to the first eigenfunctions appears as the third term of the bound, which does not depend on the number of samples $n$. If the target is exactly view-invariant the term vanishes; if its positive-pair discrepancy is positive the term is positive. The result is again an upper bound for linear predictors on a fixed population kernel under the same view distribution.

The empirical evidence shows that the trade-off is present in standard contrastive training. Adding an augmentation that is useful for one task can reduce accuracy on a task whose label is changed by that augmentation, and augmentations chosen for one set of invariances can be poor for downstream tasks that need the opposite invariances.

![[Rotation augmentation reduces rotation classification accuracy]]

![[Downstream tasks prefer opposite invariances to standard augmentation]]

These experiments report linear-probe accuracy differences in particular training setups (Table 1 of [[xiao2021what]]; Table 5 of [[ericsson2021why]]).

A final empirical result studies a multi-task setting in which a single model must learn features for multiple tasks that are not known in advance ([[tamkin2022feature]], Section 5). On multi-task synthetic data, augmentations that stochastically destroy an overlaid feature can still yield representations with good linear-probe accuracy on both the main task and the overlaid-feature task, and often outperform expert augmentations.

![[Label-destroying augmentations can preserve good representations on multiple tasks]]

The source interprets this through a feature-dropout mechanism: a destructive perturbation can prevent one feature from dominating learning and allow other features to be learned, provided the label information remains accessible often enough across views. Viewmaker augmentations can destroy an overlaid feature on a fraction of views while the learned representation still learns both tasks ([[tamkin2022feature]], Section 3.3, Figure 4).

## What a solution would have to show

A solution would be a theorem, or a matching construction and experiment, that characterizes the downstream labels that cannot be predicted from a contrastive representation under a specified augmentation distribution and encoder class.

A positive answer would exhibit conditions on the augmentation kernel and the hypothesis class under which every representation that minimizes a stated contrastive objective (or every representation with contrastive loss below a threshold) has downstream error bounded below by a quantity above chance for every predictor, including nonlinear predictors, that sees only the representation. A lower bound on the best possible predictor from the augmented views alone would settle the information about the label that is absent from the augmentation distribution; a characterization of the minimizers of the contrastive loss in a nonlinear encoder class would settle the part present in the augmented views that the representation class or contrastive objective discards; and an analysis at finite sample size and under a stated training algorithm would settle finite-sample and optimization error.

A negative answer would give, for a stated encoder class and augmentation distribution, a downstream label whose every contrastive minimizer retains enough information about the label for a predictor to beat chance, perhaps by showing that the augmentation leaves a task-relevant factor recoverable on a positive fraction of views or that the representation class separates the conflicting classes despite the inconsistency of individual views. The empirical multi-task result on label-destroying augmentations shows that good accuracy on both tasks can coexist with a positive per-view destruction rate ([[tamkin2022feature]], Section 3.3, Figure 4).

What the results above leave out of both answers is substantial:

- The spectral and fixed-feature bounds are population bounds for linear probes on representations in restricted function classes; they do not give lower bounds, do not characterize nonlinear predictors, and do not determine which minimizer a training algorithm reaches.
- The fixed-feature bound depends on the chosen feature map through a regression term and on its spectrum; a solution must say how the feature class interacts with the augmentation distribution rather than treating the feature map as given.
- The information-theoretic optimality result assumes the downstream task is known and that the views retain all task information; it characterizes optimal views rather than predicting the loss from an arbitrary augmentation distribution and an unknown task.
- The kernel bound assumes a fixed positive-pair distribution shared between pretraining and downstream evaluation and measures approximate invariance of a given target; it does not start from a natural label and ask whether it becomes unlearnable.
- The empirical results compare a finite number of augmentations, architectures and linear evaluation protocols on image and audio benchmarks; they do not test whether a label is recoverable by a nonlinear probe or prove impossibility over all representations in a class.
- The reviewed theoretical results treat a single downstream labeling, while [[tamkin2022feature]] empirically studies datasets with two downstream tasks.

## Approaches tried

**Infer the loss from the augmentation graph through label recoverability** ([[haochen2021provable]]). The paper defines the population augmentation graph and the spectral contrastive loss, shows that minimizers recover the graph's top eigenvectors, and proves a linear-probe error bound proportional to the error of recovering labels from augmentations divided by the square of a partition conductance (Theorem 3.8). It reaches a clean recovery guarantee when augmentations of different classes are disconnected, and it shows how a positive label-recovery error enters the bound. It stops at an upper bound on a population minimizer in a hypothesis class containing that minimizer; it has no lower bound, no statement for a label that is unrecoverable from the learned representation, and its guarantee weakens when the augmentation graph is close to disjoint.

**Make the bound depend on the representation class and on augmentation inconsistency** ([[saunshi2022understanding]]). The paper first shows that function-class-agnostic transfer bounds can be nearly vacuous for disjoint augmentations (Corollary 4.1) and that the spectral guarantee of HaoChen et al. becomes non-vacuous for approximately disjoint augmentations only under a stringent bound on the contrastive loss (Lemma 4.4), then defines augmentation inconsistency and proves a bound for representations linear in fixed features in terms of the smallest inconsistency, the feature regression error and the spectral sub-optimality of the representation (Theorem 4.5). It goes further than the function-class-agnostic bounds by isolating the part of the error caused by augmentations whose class label conflicts with the original input. It stops at population bounds for linear-in-fixed-features representations with finite sets, binary labels and linear probes, and at existence results showing that a bad minimizer can exist rather than characterizing which labels every minimizer loses.

**Optimize views through task information** ([[tian2020what]]). The paper defines minimal sufficient encoders and the optimal representation of a task, proves the InfoMin principle that the best views retain all task information while minimizing the mutual information between views, and identifies the missing-information regime in which views share less than the task requires. It provides the information-theoretic language in which discarding a task-relevant factor is a loss, and it supports the principle with experiments on spatial, color and augmentation views. It stops at a characterization conditional on the downstream task and on minimal sufficient encoders; it does not specify which augmentation distributions leave a given label in the missing-information regime or derive the representation that a network trained with an augmentation will retain.

**Bound the price of an approximately view-invariant target** ([[johnson2023contrastive]]). The paper interprets contrastive learning as approximating a positive-pair kernel, shows that population Kernel PCA on the kernel yields a minimax-optimal basis for targets with small positive-pair discrepancy (Theorem 4.1), and bounds the excess risk of a constrained empirical risk minimizer by a sampling term plus the square root of the discrepancy over the spectral gap (Proposition 4.2). It bounds the approximation error from using only the leading eigenfunctions by a term independent of the number of unlabeled samples. It stops at linear predictors on the top eigenfunctions of a fixed population kernel, with the same view distribution at pretraining and downstream, and treats approximate view-invariance as an assumption on the target rather than as a consequence of an augmentation distribution.

**Retain separate invariances through architecture** ([[xiao2021what]]). The paper measures that adding rotation augmentation to MoCo reduces linear-probe accuracy on a rotation-sensitive task, and that color augmentation affects fine-grained classification; it proposes Leave-one-out Contrastive Learning, with multiple embedding spaces each invariant to all augmentations but one, and reports gains on downstream benchmarks and robustness datasets. It shows empirically that the loss is real and that changing the architecture and objective can recover much of the harmed task. It stops at measurements on fixed datasets and linear evaluation protocols, and its remedy changes the representation rather than predicting which labels would be lost by a single invariant encoder.

**Separate spatial and appearance invariances empirically** ([[ericsson2021why]]). The paper pretrains models with spatial-only, appearance-only and default augmentations and compares them on recognition and pose-related tasks; appearance-trained features outperform spatial-trained features on the 300W and Leeds Sports Pose tasks, outperform default on 300W, and are slightly below default on Leeds Sports Pose, while default or spatial dominate the recognition benchmarks, and a fusion of features improves across tasks. It documents that downstream tasks prefer opposite invariances and that a single augmentation choice trades one group of tasks against another. It stops at empirical comparisons of frozen features with linear readouts and does not establish which information is unrecoverable or prove that a nonlinear head could not recover it.

**Use destructive augmentations as feature dropout** ([[tamkin2022feature]]). The paper shows that Viewmaker augmentations that stochastically destroy an overlaid feature can still yield good linear-probe accuracy on both the main task and the overlaid-feature task, and analyzes a linear model in which noise on one feature lets other features be learned faster (Theorem 4.1). It explains how a label-destroying augmentation can help when multiple tasks must be represented and when the feature is preserved on a positive fraction of views. It stops at four synthetic multi-task datasets, a linear theoretical model and generated perturbation networks; it does not give a condition for when a label becomes impossible or a lower bound for a general augmentation distribution.
