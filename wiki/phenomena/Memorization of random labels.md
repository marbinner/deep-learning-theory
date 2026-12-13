---
type: phenomenon
aliases: [Fitting random labels, Random-label memorization]
summary: Standard networks fit randomly labelled data, reaching zero training error on CIFAR-10 and near-perfect accuracy on ImageNet while test error is at chance.
home:
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: ["[[Generalization puzzle]]", "[[Interpolation]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Standard networks fit randomly labelled data, reaching zero training error on CIFAR-10 and 95.20% top-1 training accuracy on ImageNet, while test error is at chance.

**Memorization of random labels** is the observation that a neural network trained on data whose labels have been randomized still fits its training set, while its test error rises to the chance level. [[zhang2017understanding]] reported it for standard image classifiers in 2017; the finding matters because the network, its size, its optimizer and its hyperparameters are unchanged when the labels are randomized, so the jump in test error is not explained by a change in the model or its capacity.

## The phenomenon

The experiment is a randomization test. Train a network on the true labels, then train the same network with the same hyperparameters on a copy of the data whose labels have been replaced by random ones. [[zhang2017understanding]] report that the second run still fits the training set, while its test error is at chance.

![[Deep networks fit random labels]]

On CIFAR-10, Inception, AlexNet and multilayer perceptrons reach 100% or close to it; on ImageNet, Inception V3 reaches 95.20% top-1 training accuracy. Test accuracy is at the chance level in every case, so the generalization error jumps to chance from true-label test errors of 11% to 24% on CIFAR-10 for the convolutional networks and 47% to 50% for the multilayer perceptrons (Table 1), and from 22.16% top-1 on ImageNet with all regularizers on (Table 2), without a change in the model or the optimizer. The same holds when the inputs rather than the labels are randomized: with shuffled pixels, independent random pixels and Gaussian pixels, the networks still fit. With partially corrupted labels, the training error stays at zero at every level of corruption, and the test error rises steadily to the chance level ([[zhang2017understanding]]).

## The smallest model that shows it

The capacity to fit an arbitrary labelling is not special to deep networks. Take a linear model with $n$ inputs in $\mathbb{R}^p$ and $p \ge n$. If the design matrix $X$ has rank $n$, the equation $X w = y$ has a solution for every label vector $y$, so a linear predictor can interpolate any labelling (see [[Minimum-norm least squares estimator]]); [[zhang2017understanding]] use this linear case in Section 5. What is special is that gradient-based training of a network finds such a fit without being told to.

[[zhang2017understanding]] prove that even a two-layer network has enough finite-sample capacity.

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

The construction uses one hidden ReLU unit per training point. It chooses the hidden weights so that the activations of the points form an invertible lower-triangular matrix, and then solves for the output weights ([[zhang2017understanding]], Appendix C). The theorem is about representation: it says that a setting of the weights exists, not that stochastic gradient descent finds it. It also does not say anything about the test error of the fitted network. The empirical statement that training does find such fits is [[Deep networks fit random labels]]; the general question of how many points a network of a given size can memorize is [[Memorization capacity]].

## Explanations

[[zhang2017understanding]] write that "the reasons for why optimization is empirically easy must be different from the true cause of generalization" (Section 6).

The capacity theorem says that a setting of the weights exists; it says nothing about how that setting is found or about the test error of the fitted network. [[zhang2017understanding]] argue that VC dimension, Rademacher complexity and uniform stability cannot separate a network trained on true labels from the same network trained on random labels: the first two measure the capacity of the hypothesis class and are large enough to fit random signs, and uniform stability is a property of the algorithm that does not depend on the labels. See [[Generalization puzzle]], [[Uniform convergence]], [[Rademacher complexity]] and [[Algorithmic stability]].

[[arpit2017closer]] look at the optimization path as well as the capacity. They report that real and random data lead to qualitatively different training behaviour.

![[Training on random labels differs qualitatively from training on real labels]]

[[arpit2017closer]] report that the optimization is content-aware: when a training set mixes real and random labels, the network learns the real patterns first and fits the random labels later.

![[Networks learn simple patterns before fitting random labels]]

[[maennel2020what]] ask what the network learns when the labels are random, rather than why it fits them. They prove that, in their setting, the first-layer weight covariance is aligned with the covariance of the inputs even when the labels are independent of the inputs.

![[First-layer weights trained on random labels align with the input covariance]]

The capacity theorem says that a fit exists; the results of [[arpit2017closer]] say that the path by which gradient descent reaches the fit depends on the data; the result of [[maennel2020what]] describes a property of the learned first layer. None of them is a theory of why the test error on real labels is small, which [[zhang2017understanding]] say is still missing.

## How robust is it?

The fit is reported across several architectures and two datasets: Inception, AlexNet and multilayer perceptrons on CIFAR-10, and Inception V3 on ImageNet. It also survives the replacement of the images by shuffled pixels, random pixels and Gaussian noise, and every level of partial label corruption ([[zhang2017understanding]]).

Explicit regularization does not reliably remove it.

![[Explicit regularization does not reliably prevent fitting random labels]]

The fit is not always perfect. On ImageNet, Inception V3 reaches 95.20% top-1 training accuracy rather than 100%; the authors write that hyperparameter tuning could probably close the gap. On CIFAR-10, AlexNet with weight decay fails to converge on random labels, although Inception and the multilayer perceptrons still fit ([[zhang2017understanding]]).

[[arpit2017closer]] report that explicit regularizers can slow or reduce the fitting of random labels while the best clean validation accuracy stays roughly the same.

![[Regularization can slow memorization without hurting clean accuracy]]

## What is not understood

[[zhang2017understanding]], [[arpit2017closer]] and [[maennel2020what]] leave several questions open.

- **Why optimization is easy.** The capacity theorem says a fit exists but not why stochastic gradient descent finds it. [[zhang2017understanding]] write that the reasons for easy optimization must differ from the cause of generalization.
- **What property of the data matters.** [[arpit2017closer]] define the effective capacity of an algorithm as the set of hypotheses it can reach on some dataset, and argue that it depends on the data and not only on the architecture and optimizer. They support this with experiments, not with a theorem.
- **What the network learns.** [[maennel2020what]] prove that the first-layer covariance is aligned with the input covariance, and report the shape of the map from the eigenvalues of one to the eigenvalues of the other. They write that the optimal shape of this map, and whether it has an analytical description, is an open question.
- **Whether real data is memorized in the same way.** [[arpit2017closer]] report differences between training on real and random data and conclude that networks probably do not memorize real data in the same manner that they memorize random labels. They do not prove this.

A theory that predicts which architectures and datasets fit random labels, and what they learn while doing so, is not given by [[zhang2017understanding]], [[arpit2017closer]] or [[maennel2020what]].