---
type: open-problem
summary: "Which geometries of the clean data let a network fit corrupted labels without changing the decision boundary near clean examples?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For a training sample whose labels are partly corrupted, what geometric property of the clean inputs decides whether a network can fit the corrupted labels while the predictions near the clean examples stay the ones the clean labels ask for — and what is the cost, in distance from the initialization, of fitting the corrupted ones?

> [!notation]
> - $\delta$ — the separation of the class labels, as in [[Clusterable inputs with separated class labels]].
> - $\varepsilon_{0}$ — the radius of the clusters around their centers and the distance of the two nearby inputs, as in [[Clusterable inputs with separated class labels]] and [[Fitting one corrupted label close to a clean one moves the weights far from the initialization]].
> - $\rho$ — the fraction of the labels of every cluster that carry a reassigned label, as in [[Corruption on a fraction of the labels of every cluster]].

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own: what is missing is a precise statement of which geometries of the clean data, under which training rule and on which network, let a fit of the corrupted labels leave the decision boundary near the clean examples unchanged. What is missing in every partial result below is the geometry as the object of the statement: each proves robustness for one data model — clusterable inputs, a two-cluster Gaussian mixture, an SVHN sample — and none says what property of a general clean dataset the fit has to respect for the boundary near the clean examples to hold. A precise answer would name that property and show that it decides the outcome, in the way the two-patch results of [[Benign interpolation with learned features]] state a threshold on the sample size and the signal-to-noise ratio for the outcome they prove.

Two readings of "near the clean examples" are in the sources, and the results below answer the first and not the second. The first is the labels predicted at the clean inputs themselves: does training on corrupted labels still predict the ground-truth labels of the training points? The second is the decision boundary measured between the clean examples and the corrupted ones nearby: does the boundary move at all? [[li2019gradient]] answers the first with its Theorem 2.2 and gives the cost of the second with its Theorem 2.3, and its own conclusion says the two are connected by a gap in the distance to the initialization (Section 6 of [[li2019gradient]]).

## What is known

The concept page [[Learning with noisy labels]] collects what is known about the two phases of learning under corrupted labels, the losses that leave the best classifier unchanged under uniform noise, and the regularization that uses the early-learning phase; the question of this page is the geometry of the clean data that decides the outcome. The two theorems of [[li2019gradient]] are the direct evidence, and they are about one geometry: a clusterable dataset, unit-norm inputs in balanced clusters of small radius around unit-norm centers, with class labels separated by at least $\delta$ and clusters of different classes at least $2\varepsilon_0$ apart, and a corruption that reassigns at most a fraction $\rho$ of the labels of every cluster. On that geometry, early-stopped gradient descent on a one-hidden-layer network predicts the ground-truth label function near every cluster center while the weights stay near the initialization:

![[Early stopping predicts the true label near every cluster under constant corruption]]

The companion theorem says what fitting a corrupted label costs. To fit two inputs of size at most $\varepsilon_0$ apart with labels of size at least $\delta$ apart — one clean and one corrupted — a randomly initialized one-hidden-layer network must have moved from its initialization by at least the label separation over the input distance, up to a constant that depends on the bound on the activation's derivatives:

![[Fitting one corrupted label close to a clean one moves the weights far from the initialization]]

The source reads the two together as a gap: a network that fits only the clean labels stays within a small neighborhood of the initialization whose size does not depend on the corruption, while the model that fits the corrupted labels has to traverse a larger distance (Section 6 of [[li2019gradient]]). The geometry that makes this work is the cluster structure: the Jacobian of the network on a clusterable dataset has a low-rank structure that separates the clean residual, which lives in its large singular subspace, from the corrupted one, which lives in the small one (Section 2.2 of [[li2019gradient]]).

The same question has been answered in other geometries, each in one setting. On two Gaussian clusters with labels replaced uniformly over the two classes, a linear classifier trained by gradient descent on the cross-entropy spends an initial stretch in which the negative gradient stays correlated with the true separator and then memorizes every noisy label, with the two phases separated in time:

![[Early learning and memorization in a two-cluster linear model]]

On image classification the two phases appear in the measurements. Standard classifiers fit CIFAR-10 perfectly at every level of label corruption, and their test error rises gradually to chance as corruption increases:

![[Deep networks fit corrupted labels and lose accuracy gradually]]

And a network reaches its best validation accuracy before it fits the random labels, while the complexity of its decision boundary, measured by the critical sample ratio, grows as it fits the noise:

![[Networks learn simple patterns before fitting random labels]]

The cost of a fit is also measured where it can be proved. In an overparameterized linear regression with label noise, every exact fit of the noisy labels pays a test error at least the noise seen through the inverse of the Gram matrix of the whitened training inputs:

![[Every exact fit of noisy labels costs at least the noise seen through the inverse design]]

On MNIST diluted with uniformly random labels, the number of clean examples needed to reach a target test accuracy appears to grow slightly faster than linearly in the ratio of noisy to clean examples:

![[Training on diluted labels raises the critical number of clean examples above linear in the noise ratio]]

What decides whether the cost is large is the spectrum of the data. Under sub-Gaussian covariates, the noise part of the risk of the minimum-norm interpolant is small exactly when the effective rank of the covariance in its low-variance directions is large compared to the sample size; Theorem 4 makes this explicit: the risk is bounded when the first effective rank that reaches a constant multiple of the sample size is itself below a constant multiple of $n$:

![[Effective ranks characterize benign overfitting in linear regression]]

And early stopping, which a previous result says acts as an effective ridge penalty for wide networks, is expected to turn one into a network that fits benignly (Section 3 of [[mallinar2022benign]]); on binary SVHN its early-stopped Wide ResNets approach benign fitting as the sample size grows:

![[Early stopping acts as an effective ridge and fits benignly]]

On the other side, wide ResNets trained to interpolation on binary SVHN with label noise have a test error that stays above the error of the best possible classifier as the sample size grows:

![[Interpolating networks on noisy SVHN overfit in a tempered way]]

And the early-learning phase can be used rather than only described: a ResNet-34 trained with early-learning regularization reaches higher test accuracy than cross-entropy training and than robust-loss methods on CIFAR-10 and CIFAR-100 with symmetric label noise from 20% to 80%:

![[Early-learning regularization improves accuracy under symmetric label noise]]

## What a solution would have to show

A solution would have to say, for a network and a training rule, which geometric property of the clean data decides whether the corrupted labels can be fitted without changing the predictions near the clean examples, and prove that the property is the one that decides. Concretely it would have to reach three things the results above do not:

- a statement about the decision boundary near the clean examples, not only about the labels predicted at the training inputs: [[Early stopping predicts the true label near every cluster under constant corruption]] says what the early-stopped network predicts near the clusters, and says nothing about how far the boundary between a clean example and a corrupted one moves when the corrupted label is fitted;
- a geometry that is not a clusterable dataset with balanced clusters on the unit sphere: the low-rank Jacobian argument of [[li2019gradient]] uses the cluster structure, and no result below covers data whose clean geometry is a continuum, a mixture of shapes, or clusters of unequal size;
- a cost that is measured against the clean data itself: [[Fitting one corrupted label close to a clean one moves the weights far from the initialization]] bounds the distance to the initialization for one pair of inputs, and [[Every exact fit of noisy labels costs at least the noise seen through the inverse design]] measures the cost through the Gram matrix of the training inputs; a solution would have to relate the two — the distance the network must travel to fit the corruption, and the change of the boundary near the clean examples that the travel causes.

What the results above leave out is exactly these three. They prove robustness or memorization in single settings, and the settings are the data models of their proofs. A solution that only extended [[li2019gradient]] to a second clusterable dataset would not answer the question.

## Approaches tried

The approaches below each answer the question in one geometry and stop at the boundary of that geometry.

**The low-rank Jacobian and the distance to the initialization** ([[li2019gradient]]) proves that on a clusterable dataset with a constant fraction of corrupted labels per cluster, gradient descent on a one-hidden-layer network with early stopping predicts the ground-truth label function near every cluster center while the weights stay near the initialization (Theorem 2.2, stated as [[Early stopping predicts the true label near every cluster under constant corruption]]), and that fitting two nearby inputs with separated labels forces the weights at least the label separation over the input distance, up to a constant depending on the bound on the activation's derivatives, from the initialization (Theorem 2.3, stated as [[Fitting one corrupted label close to a clean one moves the weights far from the initialization]]). It went as far as a proof that early stopping is robust to a constant corruption and that overfitting costs distance, on one geometry, with the Lemma 6.1 bound on the distance needed to fit the corrupted labels read together with the upper bound of Theorem 2.2 as a gap (Section 6). It stops at one hidden layer with a fixed readout, a deterministic clusterable dataset on the unit sphere with balanced clusters, and a step size and a width the statement fixes; the authors list deeper architectures and more complex data models as future work (Section 4 of [[li2019gradient]]).

**The two phases of a linear classifier** ([[liu2020early]]) proves that on two Gaussian clusters with labels replaced uniformly over the two classes, a linear classifier trained by gradient descent on the cross-entropy has an early-learning phase in which the negative gradient stays correlated with the correct separator and a memorization phase in which it fits every noisy label (Theorem 1, stated as [[Early learning and memorization in a two-cluster linear model]]). It went as far as a proof that both phases occur in a high-dimensional linear model; [[liu2020early]] cite [[arpit2017closer]] and [[zhang2017understanding]] for the phenomenon its theorem proves. It stops at a linear classifier, at a two-cluster Gaussian mixture, and at the asymptotic regime in which the sample size and the dimension grow together with the ratio just below one; the paper writes that bridging the linear and nonlinear models is left for future work (Section 5 of [[liu2020early]]).

**The spectrum of the data covariance** ([[bartlett2020benign]], [[muthukumar2020harmless]], [[mallinar2022benign]]) characterizes when an exact fit of noisy labels is harmless: the minimum-norm interpolant's noise risk is small exactly when the covariance has a large effective rank in its low-variance directions and Theorem 4 bounds the risk when the first effective rank reaching a constant multiple of the sample size is itself below a constant multiple of $n$ ([[Effective ranks characterize benign overfitting in linear regression]], Theorem 4 of [[bartlett2020benign]]), every exact fit of the noisy labels pays a test error at least the noise seen through the inverse Gram matrix ([[Every exact fit of noisy labels costs at least the noise seen through the inverse design]], Corollary 1 of [[muthukumar2020harmless]]), and a ridge parameter or a slow enough kernel eigenspectrum leads to benign fitting under kernel ridge regression, with early stopping for wide networks expected to play that role ([[Early stopping acts as an effective ridge and fits benignly]], Section 3 of [[mallinar2022benign]]). It went as far as criteria on the covariance spectrum and on the ridge parameter that decide the cost of the fit, in linear regression and in kernel regression. It stops at a covariance spectrum: the criteria are conditions on the eigenvalues of the data covariance, and they say nothing about the geometry of the clean inputs near which the boundary would have to hold.

**The two phases in networks and the cost of the noise** ([[zhang2017understanding]], [[arpit2017closer]], [[rolnick2018robust]]) measures what fitting the corrupted labels costs in image classification: the test error rises with the corruption level towards chance ([[Deep networks fit corrupted labels and lose accuracy gradually]], Section 2.1 of [[zhang2017understanding]]), the validation accuracy peaks before the network fits the random labels while the decision boundary's complexity grows ([[Networks learn simple patterns before fitting random labels]], Section 4 of [[arpit2017closer]]), and on diluted MNIST the number of clean examples needed for a target accuracy appears to grow slightly faster than linearly in the noise ratio ([[Training on diluted labels raises the critical number of clean examples above linear in the noise ratio]], Figure 9 of [[rolnick2018robust]]). They went as far as measurements of the cost on real data, at several corruption levels. They stop at the measurements: no geometry of the clean data is identified as the thing that decides, and the corruption is uniform random labels rather than a corrupted label near a clean example.

**Using the early-learning phase** ([[liu2020early]]) turns the observation into a method: a regularization term that keeps each prediction close to a running average of its earlier predictions, so that the examples with correct labels keep contributing to the gradient after they have been fitted ([[Early-learning regularization improves accuracy under symmetric label noise]], Section 4 of [[liu2020early]]; its accuracy against the compared methods is Table 1, Section 6). It went as far as higher test accuracy than cross-entropy training and than robust-loss methods on CIFAR-10 and CIFAR-100 with symmetric label noise. It stops at the symmetric noise model of its experiments and at the networks it trains; it does not say which geometries of the clean data the method protects.

None of these reaches a geometry of the clean data that is not a clusterable dataset or a covariance spectrum, a statement about the boundary near the clean examples rather than the labels at the training inputs, or a cost measured against the clean data itself; together they map the frontier that the question asks to go beyond.