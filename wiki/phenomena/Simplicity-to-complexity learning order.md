---
type: phenomenon
summary: "Networks fit simple functions first and add complexity as training proceeds."
home:
  - "[[Phenomena]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Simplicity bias]]", "[[Learning dynamics of deep linear networks]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> On binary classification tasks an SGD-trained network is explained first by a linear classifier; on a binary CIFAR-10 task reference classifiers of increasing depth explain its later performance, and in a deep linear network with a training-aligned student the singular modes follow an order from the largest singular value downwards, by the exact learning curve reviewed in [[lampinen2019analytic]].

**Simplicity-to-complexity learning order** is the observation that a network trained by stochastic gradient descent does not learn all of its function at once: the performance it achieves in the first epochs is explained by a simple function, such as a linear classifier, and more complex functions are added as training proceeds. [[nakkiran2019sgd]] state the hypothesis and give evidence for it on binary classification tasks, and [[arpit2017closer]] report an ordering of the same kind on datasets whose labels are partly random. The order matters because it says what a network reaches before it can fit anything hard, and so it bears on why an overparameterized network can generalize at all; the sources present it as an observed property of the networks they trained, not as a proved property of every network.

## The phenomenon

The clearest form of the observation compares the network with a linear classifier at every step of training. [[nakkiran2019sgd]] measure how much of the network's mutual information with the label is shared with a linear classifier fitted to the data, and how much remains when the linear classifier is known.

![[SGD learns a linear classifier before a nonlinear one]]

In the first phase the linear classifier accounts for almost all of the network's performance, and after that phase the network's correlation with the linear classifier stays roughly constant while the network continues to fit the training set. The source reports this on four binary tasks, with convolutional networks on the image tasks and a multilayer perceptron on the synthetic one, and reads it as the network learning a linear model first and not forgetting it.

The same paper looks for the order beyond linear classifiers by using networks of increasing depth as its reference models.

![[SGD learns functions of increasing complexity]]

On a binary CIFAR-10 task, reference classifiers with two, four and six convolutional layers each explain the network's performance at the start and then successively plateau as training proceeds, so the classifier that still explains the new performance becomes deeper. The source presents this as evidence for its conjecture that SGD learns functions of increasing complexity, with the number of convolutional layers as the measure of complexity; it is an observation on one task and one family of architectures, not a theorem.

An earlier experiment shows an ordering of the same kind without a linear reference model. [[arpit2017closer]] train a network on a dataset in which a fraction of the labels has been replaced by random ones, and record the accuracy on the clean validation set and on the training set throughout training.

![[Networks learn simple patterns before fitting random labels]]

With 20% to 80% of the labels replaced, the network reaches its best accuracy on the clean validation set before its training accuracy becomes high, and its decision boundary, measured by the critical sample ratio, becomes more complex as it starts to fit the noise. The source reads this as the network learning the simple and general patterns of the real data before it fits the noise. The quantity measured here is different from the mutual-information measure of [[nakkiran2019sgd]], and neither paper states that the two observations are the same phenomenon.

## The smallest model that shows it

The model in which an order of this kind is known exactly is a deep linear network trained on a fixed linear target. There the modes of the data are learned one after another, and the order is the order of their singular values.

![[Singular modes of a deep linear network are learned in order of decreasing singular value]]

For a training-aligned student, the strength of each singular mode of the student follows a sigmoid in the corresponding singular value of the input-output correlation matrix, and its half-rise time falls roughly as the inverse of that singular value, so the modes are learned from the largest singular value downwards ([[lampinen2019analytic]]). The result is a corollary of the exact learning curve of the mode, and the source describes it as a wave of learning that sweeps from the largest singular values to the smallest.

This is a theorem about a linear map fitted to a fixed target with whitened inputs, not about a classifier trained on images. It says nothing about the complexity of a decision boundary and nothing about a network with a nonlinearity. What it supplies is a setting in which the order is exact: the simple components of the target, those with the largest singular values, are learned first, and the rest follow. [[Learning dynamics of deep linear networks]] develops the exact solution, and [[Spectral bias]] describes a different ordering, in the frequencies of the target, that a wide network shows in the kernel regime.

## Explanations

The proved explanation is the one of the deep linear model. The time constant of a singular mode falls as its singular value grows, so a mode with a large singular value rises first and a mode with a small one rises later; the ordering is a consequence of the gradient flow on the product of matrices, not of an explicit penalty ([[lampinen2019analytic]]).

The sources of this page give a mechanism only for the deep linear model. [[nakkiran2019sgd]] introduce the mutual-information measure to state the phenomenon precisely, and they explicitly leave the question of why the early phase is linear as a direction for future work. They also write that the correct measure of complexity, the one that SGD increases, is not known, and that it may depend on the data distribution, the architecture and the initialization. Their account of the later phases is therefore a description of what the measure shows, not a mechanism that produces it.

[[arpit2017closer]] approach the question from the data. They define the effective capacity of a learning algorithm as the set of hypotheses it can reach on some dataset, and argue from their experiments that it depends on the data and not only on the architecture and the optimizer. This is an argument that the data matter, not an explanation of the order in time.

## How robust is it?

The observation of [[nakkiran2019sgd]] covers four binary tasks and two architecture families: binary MNIST and two binary groupings of CIFAR-10 with a convolutional network, and a synthetic sinusoid task with a two-layer multilayer perceptron. Each experiment is repeated ten times with random initialization. The phase separation is less clear for the four- and six-layer reference classifiers than for the two-layer one, which the source attributes in part to the difficulty of recovering the best simple classifier by training a larger model on the outputs of the trained network, and in part to the number of layers being an imperfect measure of simplicity. The source states the general claim as a conjecture, not as a result.

The observation of [[arpit2017closer]] covers two-layer multilayer perceptrons on MNIST and small AlexNet-style convolutional networks on CIFAR-10, with 20% to 80% of the labels replaced. It is an empirical finding, and its measure of complexity is the critical sample ratio rather than a reference classifier.

The theorem of [[lampinen2019analytic]] is asymptotic: it holds in the limit of large input and output dimension with a fixed ratio, for a teacher of finite rank, and for a student whose singular vectors already equal those of the data. The source reports that a randomly initialized student follows the same order with a lag that grows with depth, but that is a numerical observation, not part of the corollary. The theorem does not cover a nonlinear network or a classification task.

## What is not understood

- **The right measure of complexity.** [[nakkiran2019sgd]] use the number of convolutional layers and say that the correct measure is unknown and may depend on the data, the architecture and the initialization. A measure that both increases under training and implies generalization is what the source asks for.
- **Why the early phase is linear.** The source poses the question of why its first claim holds as an important direction for future work, and offers no mechanism.
- **What produces the order.** [[nakkiran2019sgd]] attribute the order to the optimizer and to a random, non-pathological initialization, as against an arbitrary learning algorithm. [[arpit2017closer]] argue that the data matter, and the deep linear theory shows that the order follows from the gradient flow and the singular values.
- **Whether the observations are one phenomenon.** The mutual-information measure of [[nakkiran2019sgd]], the critical sample ratio of [[arpit2017closer]] and the singular-mode strengths of [[lampinen2019analytic]] are different quantities.
- **The step to deep nonlinear networks.** The proved order is for a linear network with a fixed target; the observations are on nonlinear networks trained on classification tasks.
