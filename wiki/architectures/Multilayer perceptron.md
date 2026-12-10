---
type: architecture
aliases: [MLP, Multi-layer perceptron, Fully connected network, Dense network]
summary: "The baseline architecture, to which most general theory applies."
home: "[[Architectures]]"
prerequisites: []
explains: ["[[Memorization of random labels]]"]
review: draft
---

> [!claim]
> A multilayer perceptron — a stack of dense layers with one pointwise nonlinearity applied entrywise — has no built-in structure on the inputs: it assumes nothing about how the data are organised, and it is rich enough, even shallow, to fit any labelling of any finite sample exactly.

The **multilayer perceptron** is the architecture that most of the theory in this wiki is stated for. It is the network of [[Note types and properties|the type system]]'s own examples: layers of weights, one activation function applied to every entry, no sharing and no locality. Because it encodes no structure of the data, everything it does, it does by fitting the data it is given: it fits random labels as well as real ones ([[zhang2017understanding]]), and in the limit of large width its training becomes exactly solvable as kernel regression ([[jacot2018neural]], [[arora2019exact]]). This page collects what is known about the architecture itself: what it is, what its structure assumes and what it rules out, and the theory that is specific to it. The general theory that holds for any architecture — implicit bias, double descent, mode connectivity — is stated on its own pages and linked from here.

```widget
id: wide-network-output-distribution
caption: The output of a random [[bias-free fully connected ReLU network]] at one input, against its Gaussian limit. The areas are simulations of networks of increasing hidden width $m$: for each width, 4000 hidden layers are drawn and the area is the mean of the normal densities they give the output. The curve is the standard normal density, the limit that [[Wide fully connected networks converge to a Gaussian process]] states. The variance of the output given its hidden layer has mean one at every width, so the areas approach the curve as $m$ grows. A network in which no hidden unit is on puts out exactly zero, which happens with probability one half to the power $m$; the areas leave those networks out and integrate to the share that are not, short of the curve by that share.
```

## Definition

A multilayer perceptron of depth $L$ is the map

$$f(x; \theta) = W^{(L)} \varphi\bigl( W^{(L-1)} \cdots \varphi\bigl( W^{(1)} x + b^{(1)} \bigr) \cdots + b^{(L-1)} \bigr) + b^{(L)},$$

where $x \in \mathbb{R}^{d}$ is the input, $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$ and $b^{(l)} \in \mathbb{R}^{m_l}$ are the weights and biases of layer $l$, $m_0 = d$, and $\theta$ collects every entry of every $W^{(l)}$ and $b^{(l)}$. The activation $\varphi$ is one pointwise function, applied to every entry of every hidden layer; the output layer is linear. The number of layers is counted as in the [[Notation for data and models]]: $L$ counts the output layer and not the input, so a network with $L - 1$ hidden layers has depth $L$.

Every layer is dense: each unit of layer $l$ is connected to every unit of layer $l - 1$. There is no sharing of weights across positions or across time, and no locality. The architecture is therefore specified by three numbers per layer, its widths $m_1, \dots, m_{L-1}$, and by the activation. It contains no statement about the input: it accepts any vector in $\mathbb{R}^d$.

Two special cases are named on their own pages. With no bias terms and the ReLU activation, the network is a [[bias-free fully connected ReLU network]], the form most of the infinite-width theory is stated in. With one hidden layer it is the [[Two-layer network|two-layer network]], the model system in which much of the feature-learning theory is solved. The names *multilayer perceptron*, *fully connected network* and *dense network* refer to the same architecture; the alias *perceptron* is not used here, because the [[Perceptron]] is a different, older model: a single threshold unit.

The experiments that give this page its empirical content use the architecture as practitioners did in the papers cited. [[zhang2017understanding]] test "MLP 3x512" and "MLP 1x512": fully connected ReLU networks with three and one hidden layers of 512 units. For all CIFAR-10 experiments, the paper trains with stochastic gradient descent and a momentum parameter of $0.9$, with an initial learning rate of $0.01$ for the MLPs, a decay factor of $0.95$ per epoch, and no explicit regularization for the random-label runs. [[arpit2017closer]] use two-layer multilayer perceptrons with 4096 hidden units on MNIST. [[lee2018deep]] compare fully connected networks with identical width at each hidden layer against the Gaussian process of their infinite-width limit.

## What its structure assumes

**It assumes nothing, so it can fit anything.** A multilayer perceptron of two layers and $2n + d$ weights represents every labelling of every sample of $n$ points in $\mathbb{R}^d$:

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

The construction has $n$ hidden units, one for each training point, and is a proof about representation: it says that a setting of the weights exists, not that training finds one. That the training does find such settings is the empirical finding below.

**Its structure rules out some functions.** In the linear-dynamics model of a bias-free two-layer ReLU network, the network of equation (1) of [[basri2019convergence]] — a Gaussian first layer trained and a second layer of fixed random signs — the output has no odd spherical harmonics of degree $3$ and above: in its harmonic expansion, those coefficients vanish identically, so on the circle the network cannot represent the third harmonic at all.

![[A bias-free two-layer ReLU network cannot represent odd frequencies above one]]

Adding a bias term removes the null space: the source's bias-adjusted kernel passes every frequency, and the odd frequencies are then learned at a rate similar to the even ones. The theorem is a statement about that bias-free model and its kernel, not about every bias-free network of arbitrary width and initialization.

**What it does assume is in the analysis, not in the architecture.** The theorems about wide multilayer perceptrons assume conditions on the initialization and on the width that the architecture itself does not impose: [[Gaussian initialization of a fully connected network]] and the [[NTK parameterization]] for the kernel limits, [[activation with a linear envelope|a linear envelope]] on the activation for the Gaussian-process limit, and [[wide hidden layers]] for every infinite-width statement. Each of these is a condition on the setup, stated on its own page, and each excludes setups the architecture would otherwise allow.

## Theory specific to it

**It fits random labels.** Networks of this architecture fit labels that carry no information about the inputs:

![[Deep networks fit random labels]]

On CIFAR-10 the two multilayer perceptrons of [[zhang2017understanding]] reach 100.0% and 99.34% training accuracy on randomly labelled data, with test accuracy at 10.48% and 10.61%, at the chance level of 10%; on true labels with no explicit regularization they reach 52.39% and 50.51% test accuracy. Explicit regularization does not prevent the fits: with weight decay turned on at its default coefficient, the three-layer network still reaches 100% training accuracy and the one-hidden-layer network 99.21% ([[Explicit regularization does not reliably prevent fitting random labels]]). The same happens with the inputs randomized instead of the labels.

The fits are not uniform over the examples: on real data some examples are consistently easy and some hard after one epoch, while on random data the differences between examples are small and the loss sensitivity is spread over nearly every example ([[Training on random labels differs qualitatively from training on real labels]]). With partly random labels the network reaches its best validation accuracy before it fits the training set, and the complexity of the learned function grows as it moves from the real labels to the noise ([[Networks learn simple patterns before fitting random labels]]). [[arpit2017closer]] define the effective capacity of an algorithm as the set of hypotheses it can reach on some dataset, and argue that it depends on the data and not only on the architecture and optimizer, supported by experiments rather than a theorem.

**In the limit of large width, training is exactly solvable.** Three limits are known for the architecture, and together they say that a very wide multilayer perceptron trained by gradient descent is a kernel method. First, at initialization the network's output is a Gaussian process:

![[Wide fully connected networks converge to a Gaussian process]]

Second, its [[neural tangent kernel]] converges to a deterministic limit at initialization:

![[The tangent kernel of a wide network converges to a deterministic limit at initialization]]

Third, the kernel stays constant during training, and the trained network is the kernel regression predictor:

![[A wide ReLU network trained by gradient flow is the neural tangent kernel regression predictor]]

The figure at the top of the page shows the first limit: the output of a random bias-free ReLU network at one input approaches the Gaussian density as the width grows. The three theorems are stated for the fully connected architecture with the conditions their pages name; at finite width the agreement with the linearized dynamics is an empirical observation ([[Finite-width networks follow the dynamics of their linearization]]).

What the limits do not say is as important as what they say. The width required grows with the number of samples and with the inverse smallest eigenvalue of the kernel matrix, and the network is scaled by a constant; this is not the parameterization of a network trained in practice. The theorems describe the lazy regime, in which the features barely move; whether gradient descent learns features in the regime practitioners use is the open problem below.

**A random network already contains a trained one.** Expressiveness of the architecture at initialization, without any training:

![[A random network contains a weight-subnetwork that approximates a bounded target network]]

A random multilayer perceptron of twice the depth of a bounded target network and polynomial width contains, with high probability, a subnetwork that approximates the target uniformly, and the number of its active weights is of the same order, up to a constant factor, as the number of the target's parameters. The statement is about representation, not about training: finding the subnetwork is computationally hard in the worst case. The original [[lottery ticket hypothesis]] of [[frankle2019lottery]] asks for a subnetwork that trains in isolation from its initialization; [[Every dense network contains a winning ticket]] states it, and it is open. [[ramanujan2020whats]] stated a stronger conjecture, that an untrained subnetwork already achieves competitive accuracy, and [[malach2020proving]] proved that form.

**What the architecture does not do.** The architecture has no built-in invariance: a convolutional network's filters are shared across positions because images have local structure, and a multilayer perceptron has none, so it must learn any symmetry from the data. On low-dimensional inputs the standard coordinate multilayer perceptron has a rapidly decaying kernel spectrum and fits low frequencies but not high ones, and a Fourier feature mapping of the inputs fixes this ([[Fourier features overcome spectral bias in coordinate MLPs]], [[A Fourier feature mapping makes the composed neural tangent kernel stationary]]).

## Open questions

The questions below are open for the multilayer perceptron.

- **What does gradient descent learn beyond the lazy regime?** The theorems above describe training at infinite width, where the network is a kernel method and learns no features. In the regime of finite width and practical learning rates, the features move, and no theory says which features a multilayer perceptron trained on real data learns. The open problem [[Feature learning in deep non-linear networks]] states the question. What is proved beyond the kernel regime is a mean-field result for a two-layer network on a classification task of its own: [[SGD trains a two-layer network to classify isotropic Gaussians]] (source [[mei2018mean]], outside the kernel regime, with the dynamics of [[SGD converges to the distributional dynamics of a two-layer network]]), and [[Grokking as delayed feature learning from a lazy start]] (source [[kumar2023grokking]]) analyses when a two-layer network leaves the lazy regime for a quadratic target and on MNIST. Neither is a theory of a multilayer perceptron on a real dataset.
- **What makes it generalize at all?** The architecture fits random labels, so its capacity cannot explain its generalization on real data. The open problem [[Non-vacuous generalization bounds at scale]] asks for a bound that is numerically meaningful for a network trained in the standard way.
- **Which subnetworks train?** The lottery ticket hypothesis, in the form [[Every dense network contains a winning ticket]] states it, is open for the architecture: whether every dense randomly initialized multilayer perceptron contains a sparse subnetwork that trains in isolation to the accuracy of the whole, in no more iterations.
- **How does depth help?** The open problem [[Role of depth in feature learning]] asks what depth adds to learning as opposed to representation. For the multilayer perceptron the question is concrete: the expressiveness theorems above hold at any depth, and the infinite-width theorems hold at any fixed depth, so no known result separates the depths of two multilayer perceptrons on what they can learn.