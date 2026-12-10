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

Every one of these is a two-layer network on a synthetic target — Gaussian, Boolean or teacher-generated. Most prove a separation for a specific algorithm and a specific target; the merged-staircase result characterizes a class, and the teacher-student result describes dynamics rather than a separation. None of them runs in a network deeper than two layers, and none of them is stated for data that is not generated by a hand-written function.

## What a solution would have to show

A solution would have to say, for a class of targets and a training rule, when gradient descent on a non-linear network leaves the kernel regime, and to prove that in that regime the network learns a feature that no fixed feature map can represent, with a sample complexity that beats every kernel method. Concretely it would have to reach three things the results above do not:

- a statement that holds for a network of depth greater than two, where the feature-learning mechanism has to survive across layers rather than in one step on one layer;
- a class of targets, not a list, for which the separation from kernel methods is proved rather than checked case by case;
- data that is not synthetic, or an argument for why the synthetic separations carry to data that is not hand-written.

What the results above leave out is exactly these three. They prove the separation for two-layer networks, for one target at a time, on data drawn from a distribution the analysis writes down. A solution that only extended them to a second two-layer target would not answer the question.

## Approaches tried

The approaches below each prove a feature-learning result in one setting and stop at the boundary of that setting.

**One large gradient step on the first layer** ([[moniri2023theory]], [[damian2022neural]]) shows that a single step of size growing as a power of the sample size adds a low-rank, task-relevant spike to the random features of a two-layer network — the spike decomposition of the trained feature matrix is [[moniri2023theory]]'s Theorem 3.1 — while [[damian2022neural]] proves an excess-risk bound for a low-degree polynomial target whose first step is penalized and whose output layer is then trained by gradient descent. The first went as far as an exact description of the feature matrix and of the training and test errors in the proportional limit; the second as far as a sample size polynomial in the dimension but not in the degree. Both stop at two layers and at a single-index or low-degree target; [[moniri2023theory]]'s two-step rule uses sample splitting, which its own future work names as a limitation, while [[damian2022neural]]'s does not split the data.

**Online SGD on the first layer** ([[ren2024learning]]) replaces the single step by online stochastic gradient descent and recovers the individual directions of an orthogonal multi-index target. The paper's analysis and its narrative of the result describe two stages: the quadratic component first finds the subspace and a higher-order component then separates the directions; the theorem itself is the accuracy and sample-complexity guarantee at the end of training, not a statement about the stages. It went as far as a near-linear sample complexity that matches the benchmark of learning $P$ single-index models with the relevant subspace known in advance, up to logarithmic terms. The paper names as its own limitations the orthogonality of the directions and the isotropy of the signal strengths, and the analysis is on the synthetic Gaussian data of the setup, in two layers.

**The mean-field regime** ([[abbe2022merged]]) characterises which Boolean targets a two-layer network trained by batch SGD learns: the merged staircase is necessary, and the target is learnable almost surely over a random choice of its Fourier coefficients when the property holds, with a measure-zero set of symmetric targets excluded. It went as far as a necessary and nearly sufficient condition. The paper itself says the condition "hinges on the particular setting" and conjectures different scaling and a role for depth away from it; the characterization covers two layers, Boolean inputs, and a target whose Fourier structure the condition can read.

**A planted parity with correlated bits** ([[daniely2020learning]]) constructs a family of distributions on which a parity is learnable by a two-layer network trained by gradient descent, while for every feature map some distribution in the family defeats every linear classifier on a bounded-norm embedding of it. It went as far as an exponential separation between a network and every kernel-like classifier. The paper's future work asks for other distribution families with the same separation and for a separation between deep and shallow networks; the construction here is a parity on two layers.

**Teacher-student dynamics** ([[goldt2020dynamics]]) computes the expected learning dynamics of a finite-width two-layer student on teacher data in the large input dimension, tracking a closed system of ODEs to within a constant divided by the square root of the input dimension in expectation, and reads the generalisation error off the solution. It went as far as a closed description of the dynamics and of the effect of the student's size. The theorem is proved for a teacher-student pair of two layers and Gaussian inputs; the paper's experiments check MNIST images, mini-batches and finite training sets, but the analysis is for the teacher-student pair of two layers.

None of these reaches a deeper network, a class of targets, or non-synthetic data; together they map the two-layer synthetic frontier that the question asks to go beyond.