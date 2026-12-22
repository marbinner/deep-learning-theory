---
type: open-problem
summary: "A theory of which features gradient descent learns beyond two layers and beyond synthetic data."
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For which targets, architectures and training rules does gradient descent on a non-linear network learn features that no kernel method on a fixed random feature map can match, and can this be characterised beyond two-layer networks on synthetic targets?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own: what is missing is a precise statement of *which* targets, of *which* depth, and under *which* training rule a network leaves the kernel regime and learns a feature that a fixed random feature map cannot represent. The pieces of that statement exist one by one — a target, an algorithm, a separation — but no source assembles them into a conjecture, and the wiki does not either.

What is agreed is the shape of the answer. A network learns features when its weights move enough during training that the function it computes is not the one a lazy network of the same width would compute: the first layer changes, and the change is aligned with the target. The question is when this happens, what it buys in sample complexity, and whether the same mechanism runs in a deeper network or on data that is not synthetic. The companion page [[Role of depth in feature learning]] asks the depth part on its own.

## What is known

What is known is a set of exact results, each in one setting, each proving a separation or a characterization that a fixed feature map does not have in that setting. They are listed below by the setting in which each holds; the page's table groups them by model system.

On Gaussian inputs with a target that depends on the input through a few directions, one large gradient step on the first layer of a two-layer network already moves the features toward the target: the step size decides how many polynomial degrees appear as spikes in the feature matrix, and each spike is aligned with a power of the direction the first step estimates from the data:

![[One gradient step adds a spike per degree to the feature matrix]]

The same two-step training, with the target a polynomial of low degree in a few directions, learns the target from a number of samples that is polynomial in the dimension but not in the degree, where a kernel method on a fixed feature map needs the degree as an exponent:

![[Gradient descent on a two-layer network learns a low-degree polynomial target]]

![[Kernel methods need polynomially many samples in the degree of the target]]

On Boolean inputs, a two-layer network trained by batch SGD in the mean-field regime learns a target whose non-zero Fourier coefficients form a merged staircase from $O(d)$ samples — almost surely over a random choice of its Fourier coefficients, with a measure-zero set of symmetric targets whose dynamics is degenerate — and the merged staircase is necessary for learnability; a parity is not in that class:

![[Batch SGD in the mean-field regime learns exactly the merged-staircase targets]]

On a family of distributions that plants a parity of a few bits and correlates those bits with the label, a two-layer network trained by gradient descent reaches small error on every member of the family, while for every feature map some member of the family defeats every linear classifier on a bounded-norm embedding of it — an exponential separation between the class of distributions a network learns and the class linear methods learn:

![[Gradient descent learns a planted parity that linear methods on any embedding cannot]]

On an orthogonal multi-index target whose link has a quadratic and a higher-order Hermite component, online SGD on the first layer recovers each individual direction with a sample complexity near-linear in the ambient dimension:

![[Online SGD recovers the directions of an orthogonal multi-index target]]

And in a teacher-student setting with finite widths and a growing input dimension, the expected learning dynamics of a two-layer student is captured by closed ordinary differential equations in the large input dimension, from which the final generalisation error is computed by numerically integrating the equations of motion:

![[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]

Two further results bear on the question from the side of the lazy regime. A network that starts lazy and later learns features can show a delayed test-error fall — grokking — without weight decay:

![[Grokking as delayed feature learning from a lazy start]]

And a two-layer network trained by one-pass SGD on two isotropic Gaussians reaches a near-optimal risk with a width proportional to the dimension:

![[SGD trains a two-layer network to classify isotropic Gaussians]]

Every one of these is a two-layer network on a synthetic target — Gaussian, Boolean or teacher-generated. Most prove a separation for a specific algorithm and a specific target; the merged-staircase result characterizes a class, and the teacher-student result describes dynamics rather than a separation.

### Networks with more than two layers

The smallest step beyond two layers is one more layer on top of random features. There a single gradient step already finds a feature that is not linear in the input, and this separates three layers from two: [[A three-layer network learns the positive part of a quadratic form that no two-layer network of polynomial size approximates]].

Theorems that follow feature learning through several non-linear layers exist for targets that are built in levels, where each layer has one level to learn. One is for deep quadratic networks: [[A deep quadratic network learns a hierarchical target in polynomial time]]. Two more recent ones have simpler targets.

In the [[Multiscale single-index model]] every layer has a single filter to find. Online SGD on all layers at once finds them, for any fixed number of layers, when the loss is the correlation of the output with the target:

![[Online SGD on the correlation loss learns every level of a multiscale single-index target]]

With the squared loss the same is proved for two levels, in [[Online SGD on the squared loss learns both levels of a two-level multiscale single-index target]].

In the [[Random hierarchy model]] the target is the label of a random grammar, and each layer learns to tell apart the symbols of one level. Here the layers are trained one after another:

![[A deep convolutional network trained layer by layer provably learns a random hierarchy model]]

A statement that does not depend on the target is known for a short window only. When every later layer starts at a much smaller scale than the one before it, the first gradient steps on a layer depend on the data, up to a remainder, only through two averages, the label-weighted mean and the label-weighted covariance of the layer's input:

![[Early layerwise gradient descent moves a weight along the label-weighted mean and covariance of its layer's input]]

The same paper proposes a procedure that keeps the leading eigenvectors of this covariance at every layer, [[Neural low-degree filtering]], as a picture of what deep networks learn. This step is a hypothesis. In an experiment, [[Layerwise gradient descent on CIFAR-10 grows the features of neural low-degree filtering one layer at a time]]; with all layers trained together the features do not appear layer by layer.

That experiment is the only statement on this page about real data. The theorem on the first gradient steps holds for every training set, and says nothing about how well the network then predicts. All other theorems here are for data that a hand-written function generates.

## What a solution would have to show

A solution would have to say, for a class of targets and a training rule, when gradient descent on a non-linear network leaves the kernel regime, and to prove that in that regime the network learns a feature that no fixed feature map can represent, with a sample complexity that beats every kernel method. Concretely it would have to reach three things the results above do not:

- a statement for deep networks that does not fit the network to the target: in the theorems for targets with levels the network has as many layers as the target has levels, and the two for convolutional networks also give the learner the target's patches; the three-layer network is a general one, but its first layer is not trained and its target has a single hidden feature;
- a class of targets, not a list, for which the separation from kernel methods is proved rather than checked case by case;
- data that is not synthetic, or an argument for why the synthetic separations carry to data that is not hand-written.

What the results above leave out is exactly these three. They treat one target or one family of targets at a time, on data drawn from a distribution the analysis writes down, and beyond three layers with a learner built for that family. The results for deep networks also trade one difficulty for another. Joint training of more than two levels by plain online SGD is proved for the correlation loss and not for the squared loss, and the theorem for the random hierarchy model trains the layers in turn. A solution that only added another target with a network made for it would not answer the question.

## Approaches tried

The approaches below each prove a feature-learning result in one setting and stop at the boundary of that setting.

**One large gradient step on the first layer** ([[moniri2023theory]], [[damian2022neural]]) shows that a single step of size growing as a power of the sample size adds a low-rank, task-relevant spike to the random features of a two-layer network — the spike decomposition of the trained feature matrix is [[moniri2023theory]]'s Theorem 3.1 — while [[damian2022neural]] proves an excess-risk bound for a low-degree polynomial target whose first step is penalized and whose output layer is then trained by gradient descent. The first went as far as an exact description of the feature matrix and of the training and test errors in the proportional limit; the second as far as a sample size polynomial in the dimension but not in the degree. Both stop at two layers and at a single-index or low-degree target; [[moniri2023theory]]'s two-step rule uses sample splitting, which its own future work names as a limitation, while [[damian2022neural]]'s does not split the data.

**Online SGD on the first layer** ([[ren2024learning]]) replaces the single step by online stochastic gradient descent and recovers the individual directions of an orthogonal multi-index target. The paper's analysis and its narrative of the result describe two stages: the quadratic component first finds the subspace and a higher-order component then separates the directions; the theorem itself is the accuracy and sample-complexity guarantee at the end of training, not a statement about the stages. It went as far as a near-linear sample complexity that matches the benchmark of learning as many single-index models as the target has directions, with the relevant subspace known in advance, up to logarithmic terms. The paper names as its own limitations the orthogonality of the directions and the isotropy of the signal strengths, and the analysis is on the synthetic Gaussian data of the setup, in two layers.

**The mean-field regime** ([[abbe2022merged]]) characterises which Boolean targets a two-layer network trained by batch SGD learns: the merged staircase is necessary, and the target is learnable almost surely over a random choice of its Fourier coefficients when the property holds, with a measure-zero set of symmetric targets excluded. It went as far as a necessary and nearly sufficient condition. The paper itself says the condition "hinges on the particular setting" and conjectures different scaling and a role for depth away from it; the characterization covers two layers, Boolean inputs, and a target whose Fourier structure the condition can read.

**A planted parity with correlated bits** ([[daniely2020learning]]) constructs a family of distributions on which a parity is learnable by a two-layer network trained by gradient descent, while for every feature map some distribution in the family defeats every linear classifier on a bounded-norm embedding of it. It went as far as an exponential separation between a network and every kernel-like classifier. The paper's future work asks for other distribution families with the same separation and for a separation between deep and shallow networks; the construction here is a parity on two layers.

**Teacher-student dynamics** ([[goldt2020dynamics]]) computes the expected learning dynamics of a finite-width two-layer student on teacher data in the large input dimension, tracking a closed system of ODEs to within a constant divided by the square root of the input dimension in expectation, and reads the generalisation error off the solution. It went as far as a closed description of the dynamics and of the effect of the student's size. The theorem is proved for a teacher-student pair of two layers and Gaussian inputs; the paper's experiments check MNIST images, mini-batches and finite training sets, but the analysis is for the teacher-student pair of two layers.

**One more layer on random features** ([[nichani2023provable]]) keeps the first of three layers random, takes one gradient step on the second and trains the output weights. The step finds a non-linear feature of the input, the target averaged with the kernel of the random layer. It went as far as targets that are a function of a quadratic form, and a separation from two-layer networks for one of them. It stopped at a first layer that is not trained; the paper names the training of both hidden layers as a hard open question (Section 6).

**Targets with one level for each layer** ([[bruna2026multiscale]], [[dai2026multiscale]], [[ren2026provable]]) goes beyond two layers by giving every layer one simple thing to learn: one filter, or the classes of patches that mean the same. The first two papers train all layers together by online SGD and follow one overlap per layer. The third trains the layers in turn and shows that the errors do not build up. They went as far as sample sizes that are powers of the input dimension, for any fixed depth under the correlation loss, and for the random hierarchy model at a depth that grows slowly. All three stop at a learner whose architecture matches the target.

**Small, separated scales** ([[dandi2026deep]]) looks for a description that holds for any target. It went as far as the form of the first gradient steps on each layer, and stopped at a window in which the weights stay at their initial scale. What happens after it is conjectured from the form of the steps.

None of these reaches non-synthetic data, or a broad class of targets with a deep network that was not made for it. The first five map the two-layer synthetic frontier. The last three go beyond two layers: for one feature above a random layer, for targets with levels, and for the first steps of training.