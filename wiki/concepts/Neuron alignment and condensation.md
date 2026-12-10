---
type: concept
summary: "From small initialization, hidden units align to a few directions before they grow."
home: "[[Feature learning]]"
prerequisites: ["[[Activation functions]]"]
frameworks: []
models: ["[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> When a network's weights start small, the source's intuitive explanation is that the direction of each hidden unit's input weight changes far faster than its length, so the weights are pulled towards a few isolated orientations; the maximal number of orientations a layer can settle on is twice the multiplicity of the activation function, a count proved in two special cases and stated as a conjecture supported by experiments in general.

A neural network does not begin with its hidden units pointing in useful directions. It begins, in the small initializations that reveal feature learning, with units whose weights are nearly zero and nearly random. What training then does is not to nudge each weight independently but to drag whole groups of them towards the same direction, until many units share an orientation and the network behaves as if it had fewer neurons. This is **neuron alignment**, and the end state, in which the orientations stop changing, is **condensation**. The phenomenon was named and studied by [[zhou2021condensation]], who tied the number of condensed orientations to the [[Multiplicity of an activation function|multiplicity]] of the activation function: an activation that vanishes to order $\mu$ at the origin lets a layer condense onto at most $2\mu$ directions. The idea concerns the small-initialization end of the [[Lazy and rich regimes|lazy/rich]] spectrum — a network that leaves its linearization — and [[luo2021phase]] place the small-initialization training of a wide two-layer ReLU network in the strongly nonlinear **condensed regime** of their phase diagram, where the input weights move far from initialization. The theory is partial: the count of orientations is proved only for a multiplicity-one activation or a one-dimensional layer input, and the general case is a conjecture; but the mechanism — orientation moving faster than amplitude — is the cleanest picture available of how a wide network reduces its effective size early in training.

## Intuition

Write a hidden unit's input weight as $w = r u$, a length $r = \lVert w \rVert$ and a direction $u$. Under [[Gradient flow (definition)|gradient flow]] the weight moves by the negative gradient of the loss, and that gradient splits into a part along $u$ and a part across it. The length $r$ changes with the along-$u$ part; the direction $u$ changes with the across-$u$ part, divided by $r$. The key observation of [[zhou2021condensation]] is that when the weights are small, $r$ is small, and the direction turns at a rate that scales like $1/r$ while the length changes at a rate that does not. So early in training the orientation whirls quickly towards a direction where the across-$u$ part vanishes, and once it is there the weight simply grows or shrinks along the line it already points on. The weight has **condensed** onto that orientation: $\dot u = 0$, which the source writes as $\mathcal{P}w = \dot w - u(\dot w \cdot u) = 0$.

Why a *few* directions, and why a number set by the activation? When the weights are small the activation is evaluated near zero, so its derivative is well approximated by its leading Taylor term, a monomial of degree $\mu - 1$ in the pre-activation, where $\mu$ is the [[Multiplicity of an activation function|multiplicity]]: the order of the first non-vanishing derivative at the origin. The direction field of the weights then becomes a polynomial equation, and the number of its stable lines is finite. For a multiplicity-one activation this count is two, the two ends of a single line; for an activation of multiplicity $\mu$ the source finds, in the cases it proves, at most $2\mu$ orientations. The data decide how many of these the run actually reaches, but not the maximum.

The source's intuitive explanation is that under small initialization the orientation $u$ varies much more quickly than the amplitude $r$, so the orientation converges rapidly into certain directions (Remark 1). The condensation "transforms a large network, which is often over-parameterized, to the one of only a few effective neurons, leading to an output function with low complexity" ([[zhou2021condensation]], Section 1), which the abstract describes as the training implicitly regularizing a network towards one with much smaller effective size.

## The smallest model that shows it

The source studies the mechanism directly in a one-dimensional synthetic experiment: it draws the direction field of the weights of one unit and counts its stable lines, and the count matches twice the multiplicity of the activation used. The mechanism is visible without any network at all — it is the direction field of a single weight under the gradient of a loss — and in that experiment every unit's field is drawn from the same set of residuals and inputs, so the units share directions by construction.

The proved count, [[A layer condenses onto at most twice the multiplicity of its activation]], is the statement for one layer in the limit as the initialization goes to zero. The one-dimensional experiment counts the stable lines of the direction field of a single weight and supports the conjecture; it is not the setting of the proved proposition, whose one-dimensional case is a layer whose input is one-dimensional. The full-network behaviour, that a whole network with small initialization condenses onto at most that many orientations, is the empirical finding of [[Networks with small initialization condense onto at most twice the multiplicity of their activation]], measured across activations on synthetic two-layer and six-layer networks, and on the fully connected layers of a ResNet-18-like network on CIFAR-10, where the activations are $\tanh$, sigmoid, softplus and $x\tanh(x)$.

## Formal statement

Condensation is defined through the direction field of a weight. The next definition fixes the terms used below.

![[Condensation of hidden weights]]

The count of orientations is set by the [[Multiplicity of an activation function|multiplicity]] of the activation, the order of its first non-vanishing derivative at the origin.

![[Multiplicity of an activation function]]

The analysis holds under a small initialization and under the assumption that the activation stays in its leading Taylor regime throughout the run.

![[Valid leading-order Taylor expansion of the activation]]

The proved result bounds the number of stable orientations of one layer's direction field, in the limit as the initialization goes to zero, for a multiplicity-one activation with arbitrary input dimension or a one-dimensional input with arbitrary multiplicity.

![[A layer condenses onto at most twice the multiplicity of its activation]]

The general case, arbitrary multiplicity with arbitrary input dimension, is stated by the source as a conjecture and supported by its experiments.

![[Maximal number of condensed orientations is twice the multiplicity of the activation]]

At infinite width the same phenomenon appears as a regime of the phase diagram. [[luo2021phase]] separate the training of a two-layer ReLU network into linear, critical and condensed regimes by how far the input weights move; in the condensed regime the input weights diverge, which is the signature of condensation.

![[In the condensed regime the input weights of a wide two-layer ReLU network move far from initialization]]

In a three-layer network the small-initialization effective dynamics is different: the source shows that, under its blow-up initial-data condition, it blows up in finite time, unlike the two-layer case, and under a final-stage condition the innermost weights of a non-empty set of units diverge along the target direction.

![[The effective dynamics of a three-layer network condenses under a final-stage condition]]

## Evidence and limits

**The count is proved only in two cases.** [[zhou2021condensation]] prove [[A layer condenses onto at most twice the multiplicity of its activation]] for a multiplicity-one activation with arbitrary-dimensional input, and for a one-dimensional layer input with arbitrary multiplicity. The general case — arbitrary multiplicity with arbitrary-dimensional input — is left open; the source says it is "equivalent to counting the number of the roots of a high-order multivariate polynomial with a special structure" and states it as [[Maximal number of condensed orientations is twice the multiplicity of the activation]]. The empirical finding [[Networks with small initialization condense onto at most twice the multiplicity of their activation]] is the evidence for the general case, read off from the cosine similarity of the weights, not from a proof that they converge.

**The result is at the initial stage, not over the whole run.** The count of orientations is a statement about the initial training stage, defined as the period over which the leading-order Taylor expansion of the activation stays valid, and about the limit as the initialization goes to zero. It is not a statement that the weights converge for a finite initialization or over the entire run, and the source does not claim one.

**Condensation in the infinite-width regime is demonstrated, not proved.** [[luo2021phase]] prove that in the condensed regime the relative change of the input weights is much greater than one for sufficiently large width ([[In the condensed regime the input weights of a wide two-layer ReLU network move far from initialization]]), but the concentration of the active neurons at discrete orientations — the condensation itself — is shown experimentally, and the source leaves its mechanism and its implicit regularization open (Sections 4.2, 6).

**The three-layer result is for the effective dynamics.** [[chen2024dynamics]] show that, under an initial-data condition that holds with probability one over the Gaussian initialization, the leading-order dynamics of a three-layer network blows up in finite time, and, under a final-stage condition supported by experiments but hard to establish in general, has a condensed solution in which the innermost weights of a non-empty set of units diverge along the target direction ([[The effective dynamics of a three-layer network condenses under a final-stage condition]]). This is the effective model obtained from the small-initialization limit, not the full finite-width gradient descent, and whether the real three-layer network blows up is not settled there.

## Relation to other ideas

- [[Condensation of hidden weights]] is the property this page defines; the page states it and the results above are about it.
- [[Low-rank bias]] is the general tendency of trained networks to have low effective rank. [[chen2024dynamics]] explore the association between condensation and the low-rank bias observed in deep matrix factorization, relating both to the possibility that a narrow network is embedded in a wider one; the present page does not claim that condensation is the mechanism of the low-rank bias in general.
- [[Neural collapse]] is a different phenomenon, of the last-layer features of each class collapsing onto simplex vertices late in training; condensation is of the hidden input weights early in training.
- [[Lazy and rich regimes]] frame the setting: condensation is what happens at the small-initialization, feature-learning end of that spectrum. [[luo2021phase]] place the small-initialization training of a wide two-layer ReLU network in the condensed regime of their phase diagram, the end beyond the [[Mean-field limit]]; that placement is luo2021phase's own, for its network and phase diagram.
- [[Implicit bias of gradient descent]] is the question of which solution training selects; the reduction of effective width by condensation is part of the implicit bias that small initialization imposes.