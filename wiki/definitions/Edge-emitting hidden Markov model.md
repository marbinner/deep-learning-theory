---
type: definition
kind: object
summary: "A finite-state generator that moves among hidden states and emits a token from a fixed vocabulary as it moves, described by token-labeled transition matrices."
source: "[[shai2024belief]]"
locator: "Section 2.1"
review: draft
---

```figure
id: belief-state-simplex
title: The belief state of a token sequence is a point of the simplex over the hidden states
about: A schematic of the Mess3 process's belief geometry: the three vertices of the triangle are the hidden states, and each point of the triangle is a belief state, a probability distribution over them; the Bayes update of the mixed-state presentation carries one point of the triangle to the next as each token arrives. The diagram draws what the definition of the belief state and the mixed-state presentation say.
frame: -0.35 .. 1.35 | -0.25 .. 1.25
let: q1 = 0.45
let: q2 = 0.3
region: (0, 0) (1, 0) (0.5, sqrt(3)/2) | | grey
text: (0.5, 0.1) | the belief simplex
dot: (0, 0) | *S*₁ | grey below
dot: (1, 0) | *S*₂ | grey below
dot: (0.5, sqrt(3)/2) | *S*₃ | grey above
dot: (q1, q2) | *q*, the belief state | second left
arrow: (q1, q2) (0.62, 0.42) | the Bayes update after one token | second right
```

An **edge-emitting hidden Markov model** is a finite-state generator of token sequences: it moves among hidden states from a finite set $\mathcal{S}$ and, as it moves from one hidden state to the next, emits a token from a predefined vocabulary $\mathcal{U}$. The model is given by token-labeled transition matrices $\{T^{(u)}\}_{u \in \mathcal{U}}$, one matrix per token, whose entries are the joint probabilities

$$T^{(u)}_{i,j} = \mathbb{P}(u, s_j \mid s_i),$$

the probability of emitting $u$ and moving to hidden state $j$ from hidden state $i$. Paths through the model produce the training sequences, and the token emitted on each transition is read off the edge, which is why the model is called edge-emitting. The Mess3 process and the RRXOR process are examples the source trains on. The source writes the vocabulary as `$\mathcal{X}$`, which the wiki reserves for an input space, and the token as `$x$`, which it reserves for an input vector; here they are $\mathcal{U}$ and $u$, and it writes `\Pr` for $\mathbb{P}$.

```quote
Paths through the HMM produce sequences of tokens from a predefined vocabulary. [...] These transitions are governed by token-labeled transition matrices $\{T^{(x)}\}$, where each $T^{(x)}_{i,j}=\Pr(x,s_{j}|s_{i})$ represents the joint probability of emitting token $x$ and transitioning to state $s_{j}$, given that the HMM was in state $s_{i}$.
```

> [!notation]
> - $\mathcal{S}$ — the set of hidden states of the model, finite; $|\mathcal{S}|$ their number.
> - $s_i$ — the $i$-th hidden state of the model.
> - $\mathcal{U}$ — the vocabulary: the finite set of tokens the model emits; the source writes it `$\mathcal{X}$`, which the wiki reserves for an input space.
> - $u$ — a token of the vocabulary.
> - $T^{(u)}$ — the token-labeled transition matrix of token $u$: its $(i,j)$ entry is the probability that, in hidden state $i$, the process emits $u$ and moves to hidden state $j$.
> - $q_\varnothing$ — the initial belief state before any token is observed; for a stationary process it is the stationary distribution over the hidden states, the left-eigenvector of $\sum_u T^{(u)}$ for the eigenvalue $1$. The source writes it `$\boldsymbol{\pi}$`; the wiki writes $\pi$ for the ratio of the circle, so this note gives the stationary distribution no symbol of its own.

## Remarks

- The source adds that this does not limit the sophistication of the training data: arbitrarily large, possibly non-ergodic models with arbitrary initial distributions over the hidden states are allowed ([[shai2024belief]], Section 2.1, footnote 1).
- Summing over the tokens gives the row-stochastic transition matrix $\sum_u T^{(u)}$ of the hidden states alone; the token-labeled matrices keep the emission information that the belief update of the mixed-state presentation needs.
- The data of the source's experiments are stationary: each batch draws sequences from the stationary distribution of the initial hidden state ([[shai2024belief]], Appendix A.6).