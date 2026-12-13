---
type: concept
summary: "Universality for sequence-to-sequence maps, and the limits set by depth, precision and circuit complexity."
home:
  - "[[Architectures]]"
  - "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A transformer can approximate any continuous sequence-to-sequence function on a compact domain, but what it can compute is bounded by depth, by the precision of its numbers and by its circuit complexity.

**Expressivity of transformers** is the study of what a transformer architecture can compute — what functions of its input it can represent with the best choice of weights — and of the costs and limits of that power. It sits between two other questions: the [[Universal approximation theorem|universal approximation]] of the classical feed-forward networks, which asks the same question for networks of any depth and width, and the learnability of transformers, which asks whether training finds the representable functions. The answers split by what is held fixed. With trainable positional encodings and a constant width, a transformer approximates every continuous sequence-to-sequence function on a compact domain; with hard attention or float precision, it cannot recognize every language; and with intermediate decoding steps its power tracks the complexity classes `TIME(t(n))` and `SPACE(t(n))`, so the number of steps is what unlocks linear-time computation. The word "expressivity" here always means the representable, not the learned: none of these theorems says that training finds the construction.

## Intuition

The attention layer is a weighted read: each position combines the values of other positions, with weights from a softmax over scores. Two features of this design drive the theory. First, the weights are data-dependent — they depend on the input through the scores — so attention can act as a selection or an average over positions rather than a fixed linear map, and a single head can extract a chosen position or a chosen subset. Second, a transformer block is permutation equivariant: it applies the same function to every position, so without positional information it cannot tell position $i$ from position $j$; trainable positional encodings are what restore that ability, and with it the ability to represent functions that are not permutation equivariant.

The limits come from the same design read in the other direction. What a transformer computes in one pass is a bounded-depth computation of a small circuit class: a log-precision transformer without decoding steps is contained in uniform `TC^0` (a bound of Merrill & Sabharwal 2023b, which [[merrill2024expressive]] cites), and constant depth cannot carry an unbounded dependency. Parity — whether a bitstring has an even number of $1$s — depends on every symbol, and a one-pass transformer cannot gather all of them; this is the mechanism behind the Parity and 2Dyck limitations of [[hahn2020theoretical]], which hold without any assumption on the activation functions or the parameter norms for hard attention, and asymptotically for soft attention. Decoding steps — emitting intermediate tokens and reading them back — are what let a transformer go beyond the constant-depth bound: each step is one pass, and $t(n)$ steps simulate $t(n)$ steps of a computation, so the number of steps is the dial that turns expressivity up to linear time and polynomial time.

## The smallest model that shows it

A one-layer, single-head self-attention layer with linear maps already shows the whole range. It approximates every truncated linear model — a linear function truncated at two levels — to error `(b-a)/p` plus a softmax error, which is $O(1/n)$ when the precision parameter `p` is taken of order $n$ (Theorem 3.1 of [[hu2025universal]]), and its softmax weights act as an interpolation-based selection among the `p` interpolation points that partition the output interval `[a,b]`. Stacking the layer on an input of $n$ example–label pairs and reading a coordinate gives one step of gradient descent on an empirical loss (Theorem 4.1 of [[hu2025universal]]), extending the ReLU-attention construction of Bai et al. (2024) to softmax attention. The same minimal model shows the limits: a single uniform attention head with float values recognizes the majority language (Theorem 3 of [[merrill2022saturated]]); and, as [[merrill2024expressive]] reports of Merrill & Sabharwal 2023b, a log-precision transformer without decoding steps is contained in uniform `TC^0` and so cannot recognize every regular language under the standard conjectures.

## Formal statement

The positive side — what a transformer can represent. The first two results hold the width fixed and the error in the $L_p$ distance over the inputs; the third holds the architecture of the block and adds linear connections around the attention layers.

![[A constant-width transformer approximates every continuous permutation-equivariant sequence-to-sequence function]]

![[Trainable positional encodings make a constant-width transformer universal on compact domains]]

![[Two softmax attention layers with linear maps approximate every continuous sequence-to-sequence function]]

The negative side — what a transformer cannot compute. The first is for hard attention, exact and not asymptotic; the second is for soft attention, asymptotic in the input length; the third fixes the datatype of the values; the fourth counts the decoding steps.

![[A hard-attention transformer cannot model Parity or 2Dyck]]

![[A soft-attention transformer converges to chance on Parity and stays separated on 2Dyck]]

![[Saturated transformers over the rationals are universal and over floats lie in TC0]]

![[Intermediate decoding steps place a transformer decoder between TIME and SPACE]]

![[A transformer can implement one step of gradient descent on linear regression]]

The in-context side of expressivity: what a transformer computes on an input of examples and a query, without any change to its weights.

![[A multi-head self-attention approximates one step of in-context gradient descent]]

The looped side of expressivity: what a transformer computes when its blocks are one shared block applied many times. [[xie2026expressivity]] prove that standard looping simulates any unshared transformer of the same depth with wider states, and that a frozen key-value cache turns the loops into a bounded-bandwidth communication channel — the two results that separate looping from depth.

![[A looped transformer simulates any unshared transformer of the same depth with wider states]]

![[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]]

## Evidence and limits

The positive results are constructions: they give weights that approximate, and say nothing about whether training finds them. The construction of [[yun2020transformers]] needs a number of blocks of order $n(1/\delta)^{dn}/n!$ to reach accuracy $\delta$ for a permutation-equivariant target, and $n(1/\delta)^{dn}$ for a general one — exponential in $dn$, the input dimension times the sequence length — and the paper argues that this order cannot be improved in the worst case (Section 4.4). The softmax results of [[hu2025universal]] keep the architecture and add linear connections, and give rates in the interpolation resolution and the number of heads but no rate in the smoothness of the target; their in-context gradient-descent theorem approximates one step of gradient descent on a bounded input, and is a construction rather than a claim about trained models.

The negative results are theorems about the architecture, not about trained models. The hard-attention limitation of [[hahn2020theoretical]] holds for every depth and every parameter magnitude, but its soft-attention counterpart is asymptotic in the input length: for every length bound, a transformer with enough heads, layers or parameter norms is perfect below it, so the theorem limits how the resources must grow with the length, not what is possible at one length. The saturated-transformer results of [[merrill2022saturated]] depend on the datatype: rationals are universal, floats lie in `TC^0`, and whether `TC^0` contains all regular languages is open, so the float bound does not settle which regular languages are recognized. The decoding-step characterization of [[merrill2024expressive]] places the log-space and context-sensitive regimes under standard complexity conjectures, some regions of its summary figure are not known to be non-empty, and its lower bounds assume idealized attention and pre-norm. None of the four negative results says what a trained transformer does on natural language.

> [!notation]
> - $\delta$ — the mesh of the grid the proof's construction works on, and the accuracy it reaches.

## Relation to other ideas

Expressivity is the representable, not the learned, and the gap between the two is where the [[Generalization|generalization]] theory lives. The in-context results connect this page to [[In-context learning]]: the construction of [[akyurek2023what]] computes one step of gradient descent on the ridge-regularized objective (Theorem 1), and the construction of [[hu2025universal]] computes one step of gradient descent on an empirical loss (Theorem 4.1). The universal-approximation results of this page are the transformer versions of the [[Universal approximation theorem|universal approximation theorem]] and of [[Approximation rates|approximation rates]]: the differences are the permutation equivariance that the first result assumes and the positional encodings of the second lift, the compactness of the domain the second assumes, and the linear connections that the softmax version adds. The saturated-transformer results of this page are stated by their own source as a comparison of datatypes: over the rationals with size-preserving internal functions a saturated transformer recognizes every formal language (Theorem 1 of [[merrill2022saturated]]), and over floats it lies in `TC^0` (Theorem 5), the datatype being the switch between the two.
