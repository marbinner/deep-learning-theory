---
type: open-problem
summary: "What depth adds to learning, as opposed to representation, in a setting that can be analysed."
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> What does depth add to the learning of a network, as opposed to the set of functions it can represent?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own. What the cited results give is one half each: an upper bound for a deep learner, or a lower bound for a learner that is not hierarchical. No cited source states an upper bound for a network of depth $L$ and a lower bound for every network of smaller depth trained by the same rule, on the same targets.

The results below each answer one half in one setting. In the settings below, depth changes learning in two ways: when the target is built as a composition of simpler functions, a deep learner learns it and a non-hierarchical one does not; and when the function class does not change with depth, the training dynamics still do. Backward feature correction ([[allen2020backward]]) accounts for the first way; the depth-dependent rates of the singular modes ([[saxe2013exact]], [[arora2019implicit]]) for the second.

## What is known

What is known is a set of results, each in one setting. Three of them concern a class of targets built as compositions of quadratic layers: a deep network is proved to learn the class, and two non-hierarchical learners are proved unable to match it with bounded resources.

The positive result is for a quadratic DenseNet trained by a variant of SGD with layerwise pre-training. On Gaussian inputs it learns a hierarchical target of depth $L = o(\log\log d)$ to any accuracy, from polynomially many samples, in polynomial time. The mechanism the paper identifies ([[allen2020backward]]) is *backward feature correction*: once the higher layers are trained, the features of the lower layers move closer to the target's, so the network is not trained layer by layer but as a whole. The result is stated for quadratic activations, for targets that are themselves networks of the same class, and for a training rule that the source constructs for the analysis.

![[A deep quadratic network learns a hierarchical target in polynomial time]]

The same paper ([[allen2020backward]]) proves two lower bounds for learners that are not hierarchical. The first is for kernel methods: for the same class, with every layer of width one, for every Mercer kernel and every sample size up to a constant times the number of monomials of degree $2^{L-1}$, at least $99\%$ of the targets have population risk bounded below by a power of the last layer's coefficient.

![[No kernel method learns the hierarchical target from fewer samples than its monomials]]

The second is for two-layer networks: every two-layer network with at most a super-polynomial number of neurons, whose activations are polynomials of degree at most $2^{L-1}$, has squared error bounded below on a target of the same class (with width $d$ in the second layer), whatever its training rule. This is a bound on what the architecture represents with that many neurons.

![[A two-layer network with at most a super-polynomial number of neurons cannot represent the hierarchical target]]

The other line of work ([[saxe2013exact]], [[arora2019implicit]]) isolates the effect of depth where the function class provably does not change. In a deep linear network the map is a product of matrices at every depth, so depth adds no expressive power; what changes is the dynamics. The strength of each singular mode of the input-output correlation obeys a scalar equation whose exponent depends on the depth, and the modes are learned one after another.

![[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]]

The same effect appears in a deep matrix factorization ([[arora2019implicit]]): the singular values of the product evolve at rates that grow with their size and with the depth, so a deeper factorization is biased more strongly towards low rank.

![[Depth makes the singular values of a deep matrix factorization grow at depth-dependent rates]]

These last two results are about linear models, where there is no non-linear feature to learn. They show that depth can change what training selects and how fast, with the set of representable functions fixed, but they do not show that a deep non-linear network learns a feature that a shallow one cannot.

## What a solution would have to show

The results above reach one half each, and leave three things out.

- **A non-linear activation and a standard training rule.** The positive result is for quadratic activations, a re-parameterized network and a layerwise schedule, not for ReLU networks trained by plain SGD (Theorem 1).
- **A lower bound for a shallow network that is trained.** The lower bounds are for kernel methods and for two-layer networks with at most a super-polynomial number of neurons and polynomial activations; a two-layer network with more neurons is outside their scope, and the paper says it knows of no other simple algorithm that learns the class in polynomial time.
- **A class of targets that is not a network of the same architecture.** Every statement above takes the target from a class that the analysis writes down, and the separations are between the deep learner and a non-hierarchical learner on a target built to be hierarchical. No cited source says which targets of a data distribution have that structure.

## Approaches tried

**Backward feature correction** ([[allen2020backward]]) is the only approach here that proves a learning result for a deep learner. It shows that a deep quadratic DenseNet trained by its variant of SGD learns a hierarchical target in polynomial time (Theorem 1), that training the higher layers reduces the error of the lower layers' features (Theorem 2), that no kernel method learns the class from fewer samples than a constant times the number of monomials of degree $2^{L-1}$ (Theorem H.1), and that no two-layer network with at most a super-polynomial number of neurons and polynomial activations of degree at most $2^{L-1}$ represents a target of the same class with error below that bound (Theorem H.6). It went as far as a separation for one class of targets, and stopped at quadratic activations, at targets from the same class as the learner, and at a training rule with layerwise pre-training and distillation regularizers. The paper says that it knows of no other simple algorithm that learns the class in polynomial time.

**Exact dynamics of deep linear networks** ([[saxe2013exact]]) takes the other route: it keeps the function class fixed and solves the dynamics. With whitened inputs and a decoupled initialization, the strength of each singular mode obeys a scalar equation whose exponent depends on the depth, so depth changes the speed at which the modes are learned while the set of representable maps is the same at every depth. It went as far as an exact solution of the learning curves in that setting, and stopped at linear networks, where there is no feature to learn in the sense of a non-linear representation.

**Deep matrix factorization** ([[arora2019implicit]]) shows that the same fixed function class can still select different solutions at different depths: the singular values of the product evolve at rates that grow with their size and with the depth, so depth intensifies an implicit bias towards low rank. It went as far as a proof for gradient flow on a factorization of any depth, and stopped at a linear model, where depth changes the solution that training selects but not the functions the model can represent.

None of these reaches a non-linear network trained by plain SGD together with a lower bound for its shallow counterpart. Together they show that depth can change learning with the function class fixed, and that a deep network can learn a class that no kernel method learns from fewer samples than its monomials, and that no two-layer network with at most a super-polynomial number of neurons represents, in two different settings.
