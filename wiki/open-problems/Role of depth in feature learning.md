---
type: open-problem
summary: "What depth adds to learning, as opposed to representation, in a setting that can be analysed."
home: "[[Open problems]]"
prerequisites: []
status: open
image: multiscale-single-index-two-levels
review: draft
---

> [!open]
> What does depth add to the learning of a network, as opposed to the set of functions it can represent?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own. What the cited results give is mostly one half each: an upper bound for a deep learner, or a lower bound for a learner that is not hierarchical. Three families of targets have both halves, but there the lower bound is for kernel methods or for what a shallow network can represent. The closest to an answer is for three layers against two ([[nichani2023provable]]). No cited source states an upper bound for a network of depth $L$ and a lower bound for every network of smaller depth trained by the same rule, on the same targets.

The results below each answer one half in one setting. In the settings below, depth changes learning in two ways: when the target is built as a composition of simpler functions, a deep learner learns it and a non-hierarchical one does not; and when the function class does not change with depth, the training dynamics still do. That a deep network learns such a target is proved for functions of a quadratic form ([[nichani2023provable]]), for targets that are deep quadratic networks ([[allen2020backward]]), for targets with one filter per level ([[bruna2026multiscale]], [[dai2026multiscale]]) and for the labels of a random grammar ([[ren2026provable]]); the depth-dependent rates of the singular modes ([[saxe2013exact]], [[arora2019implicit]]) account for the second way.

## What is known

What is known is a set of results, each in one setting. The first group concerns targets that are built in levels, of four kinds; the second concerns linear networks, where depth changes the dynamics and nothing else.

### Functions of a quadratic form

A simple target with two steps is a function of a single number, where the number is a quadratic function of the input. A two-layer network adds up functions of linear projections of the input, and has no layer in which to form the number first. A network with one more layer has one. For the positive part of a quadratic form both halves are proved for the same target.

![[A three-layer network learns the positive part of a quadratic form that no two-layer network of polynomial size approximates]]

The three-layer network is not built for the target, but only one of its hidden layers is trained, for one step.

### Targets that are deep quadratic networks

For a class of targets built as compositions of quadratic layers, a deep network is proved to learn the class, and two non-hierarchical learners are proved unable to match it with bounded resources. The positive result is for a quadratic DenseNet trained by a variant of SGD with layerwise pre-training. On Gaussian inputs it learns a hierarchical target of depth $L = o(\log\log d)$ to any accuracy, from polynomially many samples, in polynomial time. The mechanism the paper identifies ([[allen2020backward]]) is *backward feature correction*: once the higher layers are trained, the features of the lower layers move closer to the target's, so the network is not trained layer by layer but as a whole. The result is stated for quadratic activations, for targets that are themselves networks of the same class, and for a training rule that the source constructs for the analysis.

![[A deep quadratic network learns a hierarchical target in polynomial time]]

The same paper ([[allen2020backward]]) proves two lower bounds for learners that are not hierarchical. The first is for kernel methods: for the same class, with every layer of width one, for every Mercer kernel and every sample size up to a constant times the number of monomials of degree $2^{L-1}$, at least $99\%$ of the targets have population risk bounded below by a power of the last layer's coefficient.

![[No kernel method learns the hierarchical target from fewer samples than its monomials]]

The second is for two-layer networks: every two-layer network with at most a super-polynomial number of neurons, whose activations are polynomials of degree at most $2^{L-1}$, has squared error bounded below on a target of the same class (with width $d$ in the second layer), whatever its training rule. This is a bound on what the architecture represents with that many neurons.

![[A two-layer network with at most a super-polynomial number of neurons cannot represent the hierarchical target]]

### Targets with one filter per level

The [[Multiscale single-index model]] is a target whose levels are as simple as they can be: each cuts its input into patches and applies one filter and one non-linear function. A convolutional network with the same levels has one filter to find in each layer. Two papers prove that online SGD finds them all, with every layer trained at the same time and from a start of constant probability. Under the correlation loss this holds for any fixed number of levels.

![[Online SGD on the correlation loss learns every level of a multiscale single-index target]]

Under the squared loss, the usual one for regression, it is proved for two levels, with an accuracy that can be fixed in advance.

![[Online SGD on the squared loss learns both levels of a two-level multiscale single-index target]]

The restriction to two levels may not be an accident of the proof. With three and four levels [[Beyond two levels the squared loss recovers a multiscale single-index target less often than the correlation loss|the squared loss recovers the filters in fewer runs than the correlation loss]] in simulations, and no theorem says for which sizes it succeeds.

For the same target there is a lower bound on what a two-layer network can represent. It is stronger than the one for deep quadratic networks in that it allows any activation. It is weaker in two ways. The width that it rules out at a fixed error is a power of the dimension, and not super-polynomial. And it rests on two conditions on the target that have not been checked for a named activation.

![[Two-layer networks of polynomial width miss a multiscale single-index target]]

### Labels of a random grammar

The fourth kind of target is not a neural network. In the [[Random hierarchy model]] a class label generates the input through several levels of rules, and the task is to find the label. In measurements a deep network learns it from a number of examples that is a power of the input length. That such a number is enough is now proved for one deep learner, a convolutional network that is given the shape of the tree and trained one layer at a time.

![[A deep convolutional network trained layer by layer provably learns a random hierarchy model]]

That a shallow network does much worse on this task is [[Two-layer networks are cursed on the random hierarchy model|a measurement]] and not a theorem.

### Depth without a change of the function class

The other line of work ([[saxe2013exact]], [[arora2019implicit]]) isolates the effect of depth where the function class provably does not change. In a deep linear network the map is a product of matrices at every depth, so depth adds no expressive power; what changes is the dynamics. The strength of each singular mode of the input-output correlation obeys a scalar equation whose exponent depends on the depth, and the modes are learned one after another.

![[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]]

The same effect appears in a deep matrix factorization ([[arora2019implicit]]): the singular values of the product evolve at rates that grow with their size and with the depth, so a deeper factorization is biased more strongly towards low rank.

![[Depth makes the singular values of a deep matrix factorization grow at depth-dependent rates]]

These last two results are about linear models, where there is no non-linear feature to learn. They show that depth can change what training selects and how fast, with the set of representable functions fixed, but they do not show that a deep non-linear network learns a feature that a shallow one cannot.

## What a solution would have to show

The results above leave four things out.

- **A lower bound for a shallow network that is trained.** The lower bounds are for kernel methods and for what two-layer networks of bounded size can represent. A target that a network cannot represent it cannot learn, so for these targets the bounds settle the matter against two layers. None compares the samples or the steps that two depths need on a target that both can represent, and none is about a shallow network with more than two layers. For the random hierarchy model the cost of a shallow network is measured only.
- **Three or more levels under a standard loss.** With all layers trained by plain online SGD, the squared loss is covered for two levels only. For more, the known bounds do not tell whether the overlaps grow at the start ([[dai2026multiscale]], Section 4). The other proofs change the loss, the network or the schedule: the correlation loss ([[bruna2026multiscale]]), a re-parameterized quadratic network with a layerwise schedule ([[allen2020backward]]), layers trained one after another on frozen random features ([[ren2026provable]]), or a random first layer below one that takes a single step ([[nichani2023provable]]).
- **A learner that is not given the structure.** The three-layer network above is a general one, but its target has a single hidden feature. In every other positive result the learner has the depth of the target. In the two convolutional ones it also has the target's patches, and in one of them its activations and its single filter per level. How a network finds an unknown hierarchy is open, and [[ren2026provable]] names it as a question for later work (Section 5).
- **Targets that occur in data.** Every statement above takes the target from a class that the analysis writes down, and builds it to be hierarchical. No cited source says which targets of a data distribution have that structure.

## Approaches tried

**One hidden feature above a random layer** ([[nichani2023provable]]) keeps the first layer random and trains the two above it, one step on the middle layer and then the output weights. It shows that the single step finds a non-linear feature, the target averaged with the kernel of the random layer. It went as far as a separation of three layers from two for the positive part of a quadratic form, and stopped at a single feature and at a first layer that is not trained.

**Backward feature correction** ([[allen2020backward]]) is the approach here whose targets have many units in each layer. It shows that a deep quadratic DenseNet trained by its variant of SGD learns a hierarchical target in polynomial time (Theorem 1), that training the higher layers reduces the error of the lower layers' features (Theorem 2), that no kernel method learns the class from fewer samples than a constant times the number of monomials of degree $2^{L-1}$ (Theorem H.1), and that no two-layer network with at most a super-polynomial number of neurons and polynomial activations of degree at most $2^{L-1}$ represents a target of the same class with error below that bound (Theorem H.6). It went as far as a separation for one class of targets, and stopped at quadratic activations, at targets from the same class as the learner, and at a training rule with layerwise pre-training and distillation regularizers. The paper says that it knows of no other simple algorithm that learns the class in polynomial time.

**One overlap per level** ([[bruna2026multiscale]], [[dai2026multiscale]]) reduces the hierarchy to one unknown direction in each layer, so that training is followed through one number per level. It went as far as the joint training of all layers of a non-linear network by online SGD, for any fixed number of levels under the correlation loss. It stopped at one filter per layer, at patches that do not overlap, at a learner with the target's architecture, and at two levels under the squared loss. The first paper adds the bound on what two-layer networks represent, under two conditions on the target.

**Chaining single layers** ([[ren2026provable]]) trains the layers one after another and shows that each gives the next one a clean input. It states in words when this works: the output is correlated with the lower levels of the target, a lower layer does not overfit the higher part, and fitting the lower part gives features that the next layer can use (Informal Principle 1.2). [[Hierarchical learning and backward feature correction]] sets this against the case where the second condition fails. The approach went as far as a sufficient sample size whose main factor is that of the measured law, and stopped at a learner that is given the tree and at layers trained in turn.

**Exact dynamics of deep linear networks** ([[saxe2013exact]]) takes the other route: it keeps the function class fixed and solves the dynamics. With whitened inputs and a decoupled initialization, the strength of each singular mode obeys a scalar equation whose exponent depends on the depth, so depth changes the speed at which the modes are learned while the set of representable maps is the same at every depth. It went as far as an exact solution of the learning curves in that setting, and stopped at linear networks, where there is no feature to learn in the sense of a non-linear representation.

**Deep matrix factorization** ([[arora2019implicit]]) shows that the same fixed function class can still select different solutions at different depths: the singular values of the product evolve at rates that grow with their size and with the depth, so depth intensifies an implicit bias towards low rank. It went as far as a proof for gradient flow on a factorization of any depth, and stopped at a linear model, where depth changes the solution that training selects but not the functions the model can represent.

None of these reaches a non-linear network trained by plain SGD together with a lower bound for a shallow network trained by the same rule. Together they show two things in separate settings. Depth can change learning with the function class fixed. And a deep network can learn targets built in levels that a kernel method does not learn from as few samples, or that a two-layer network of bounded width does not represent.
