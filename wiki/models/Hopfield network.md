---
type: model
summary: "Associative memory as energy minimization, and the link between its modern form and attention."
home: "[[Model systems]]"
prerequisites: []
frameworks: []
explains: []
review: draft
---

> [!claim]
> A Hopfield network stores patterns as the minima of an energy that the states descend, so retrieval is optimization: present a corrupted pattern and the dynamics descends the energy toward a stored one, and the theorems prove this correction only from within a bounded number of flips ([[A dense associative memory with exponential interaction corrects random errors of order N]]). In its modern continuous form the update that descends the energy is exactly the attention mechanism of the [[Transformers|transformer]], which makes the associative-memory view and the attention view the same computation.

The **Hopfield network** is an associative memory in which the patterns to be stored are the minima of an energy and retrieval is the descent of that energy. It matters in two ways. Because the dynamics decreases a single energy, the number of patterns a network can store and the basin from which each is retrieved can be proved, not only measured. And its modern continuous form is the [[Attention mechanism|attention mechanism]] of the [[Transformers|transformer]] written as energy minimization, so the two views of attention — as routing of information and as retrieval from a memory — are one update rule. The dense memories that store more than a linear number of patterns are proposed by [[krotov2016dense]]; [[demircigil2017model]] prove the capacity figures for the $r$-body version of the generalized model and add the exponential interaction; and the modern continuous network, with its identity to attention, is due to [[ramsauer2020hopfield]], reviewed with the dense memories in [[krotov2021large]].

## Definition

![[Hopfield network (definition)]]

The definition covers both forms. In the classical form the states are binary and the weights are outer products of the stored patterns; a stored pattern is a fixed point of the update, and the asynchronous update of [[Asynchronous sign updates]] descends the energy toward a stored pattern. In the modern continuous form the states are continuous vectors in $\mathbb{R}^d$ and the stored patterns are continuous vectors, taken on a sphere in the capacity theorem ([[Continuous patterns on a sphere]]), and the update is the modern Hopfield update of [[Modern Hopfield update]], a softmax-weighted sum of the stored patterns; the patterns must be separated ([[Stored patterns separated]]) for the retrieval and capacity theorems to hold.

The two forms share one idea — patterns as minima of an energy — but differ in what is proved of them. In the classical form over-storing makes the ground state leave the stored memories entirely ([[krotov2016dense]], Section 2), and the figures that survive are stability capacities; in the modern form the update is a single contraction step whose retrieval is proved, and the identity to attention that the classical form lacks.

## Why theory uses it

- **The energy makes retrieval an optimization with a proof.** Because the dynamics decreases a single energy, the question of how many patterns a network stores becomes the question of how many local minima the energy has and whether the stored ones are the ones the dynamics reaches. This is what turns memory from a simulation into a theorem.

![[A dense associative memory with polynomial interaction stores patterns growing as a power of the number of neurons]]

The capacity grows as a power of the number of neurons when the interaction is a polynomial of degree $r$, and the exponential interaction reaches the exponential-in-$N$ regime; the corrections to corrupted patterns of [[A dense associative memory with exponential interaction corrects random errors of order N]] say that a pattern within a fraction of its flips of a stored pattern is repaired when the rate $\alpha$ is below the source's bound.

- **The modern update is one contraction step, so retrieval is one update.** The update of a modern Hopfield network pulls a state toward the fixed point of the nearest stored pattern at a rate that is exponential in the separation of the patterns, so a well separated pattern is retrieved with one update and an error that is exponentially small in the separation.

![[The update rule of a modern Hopfield network retrieves a well separated stored pattern with one update and exponentially small error]]

- **The storage is exponential in the dimension.** A modern Hopfield network with continuous patterns on a sphere stores, with high probability, exponentially many patterns in the dimension of the associative space — far beyond the linear regime that the outer-product quadratic interaction of the classical model reaches, and the reason the continuous form is the one used as a layer.

![[A modern Hopfield network stores exponentially many patterns in the dimension of the associative space]]

- **The update is attention.** With the stored patterns and the state mapped through key and query matrices and the inverse temperature set to $1/\sqrt{d_{\text{key}}}$, the update of the modern Hopfield network is exactly the scaled dot-product attention of the [[Transformers|transformer]].

![[The update rule of a modern Hopfield network is the attention mechanism of the transformer]]

This is the link the [[Attention mechanism]] page points to: the associative-memory view and the attention view are the same update, and reading the heads of a pre-trained model as the update of the network classifies them into metastable states of the memory ([[The attention heads of BERT models operate in metastable states of the modern Hopfield network]]).

## What it reproduces

**The capacity of the classical model, and its growth with the interaction.** The classical Hopfield network stores of order $0.14 N$ patterns with the outer-product weights, the figure that the spin-glass calculations of the original analysis report, which [[krotov2016dense]]'s stability computation at $n=2$ reproduces. Replacing the quadratic energy by a polynomial of degree $r$ raises the capacity to $N^{r-1}$ patterns when small errors are tolerated, and the exponential interaction to $\exp(\alpha N)$ patterns; these are the figures of [[A dense associative memory with polynomial interaction stores patterns growing as a power of the number of neurons]] (for the $r$-body dynamics of [[demircigil2017model]] and Krotov & Hopfield's assertion for the dynamics of Eq. (1)) and [[A dense associative memory with exponential interaction corrects random errors of order N]].

**The duality with a one-hidden-layer network.** The one-step update of a dense associative memory is a feedforward network with one hidden layer whose activation is the derivative of the interaction, with each memory's visible part an incoming weight and its recognition part an outgoing weight ([[The one-step update of a dense associative memory is a feedforward network with one hidden layer]]). The activation of the hidden layer is the derivative of the energy, and the common activations of deep learning — $\tanh$, ReLU — correspond to energies whose derivative they are in their asymptotics ([[krotov2016dense]], Section 5 table); the dense memories they dual describe inherit the feature-to-prototype transition ([[krotov2016dense]], Section 5).

**Attention as a Hopfield update, and the heads of BERT as its states.** The update of the modern Hopfield network is the attention of the transformer, and the heads of pre-trained [[BERT]] models, read as that update, operate predominantly in metastable states of the network: very large averaging over patterns in the lower layers, large and small averaging in the middle, medium averaging in the last ([[The attention heads of BERT models operate in metastable states of the modern Hopfield network]]).

## What it leaves out

- **The classical capacity is a figure, not a phase transition.** The $0.14 N$ and $N^{r-1}$ figures are storage capacities under a stability or a fixed-point condition; the sharp constant $0.138$ of the classical model comes from a replica calculation that is not a proof ([[demircigil2017model]], Section 1), and [[krotov2016dense]] computes its figures with a stability analysis in the limit of large $N$ and $K$ and Gaussian overlap noise.
- **The retrieval theorems are for one update and for patterns that start close.** The contraction bound of [[The update rule of a modern Hopfield network retrieves a well separated stored pattern with one update and exponentially small error]] holds for a state that starts within a distance of the pattern, and it does not say from how far a state converges; the source characterises the basins through the spheres of radius $\frac{1}{\beta N M}$ around each pattern in which convergence is proved ([[ramsauer2020hopfield]], Definition 5 and Lemma A7).
- **The identity to attention is an algebraic identity, not a claim about training.** That the update of the modern Hopfield network is the attention of the transformer says nothing by itself about how a transformer was trained; the source's own tracking of the operating classes during training ([[ramsauer2020hopfield]], Appendix A.5.1.3–4) is a separate observation, and the BERT reading is an inference-time account, not a training account.
- **The classical form has no continuous states and the modern form no spin-glass reading.** In the classical form over-storing makes neighbouring memories merge into a ground state that has nothing to do with any stored memory ([[krotov2016dense]], Section 2), and the modern network's exponential capacity is for patterns drawn at random on a sphere, a condition the binary classical model's theorems do not need: [[demircigil2017model]] prove its capacity figures for i.i.d. random binary patterns.
- **The dense memories are not trained by the energy.** The weights of a dense associative memory are set from the stored patterns by a rule, not by the descent of the memory's energy; in the classification example of [[krotov2016dense]] the memories are learned by backpropagation instead, and the duality with a neural network is a correspondence of update rules, so what training of the dual network finds is a separate question.

## Relation to other ideas

- [[Attention mechanism]] is the view of the same update as routing of information; the modern Hopfield network is its view as retrieval from a memory, and [[The update rule of a modern Hopfield network is the attention mechanism of the transformer]] is the identity between the two.
- [[Linear attention model]] is the [[Transformers|transformer]] layer with the softmax removed, the fast-weight-programmer view of attention that [[schlag2021linear]] place in the line of associative memory; the Hopfield network is the energy-minimization view of the layer with the softmax kept.
- [[Transformers]] is the architecture whose attention the modern Hopfield update computes, and whose heads the source reads as metastable states of the memory.