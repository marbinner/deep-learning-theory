---
type: result
summary: "A one-layer linear recurrent network whose state transitions are products of generalized Householder matrices with eigenvalues in the unit interval recognizes every regular language."
rigor: proved
kind: theorem
provenance: published
source: "[[grazzi2025unlocking]]"
locator: "Theorem 4"
assumes: ["[[A one-layer linear RNN with negative eigenvalues allowed]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm, regime]
models: ["[[Linear recurrent networks]]"]
about: ["[[Memory for selective recall]]"]
review: draft
---

Every regular language is recognized by a finite-precision [[Linear recurrent network (definition)|linear recurrent network]] whose state transitions are repeated products of generalized Householder matrices with eigenvalues in the interval $[-1,1]$, in the sense of a [[formal-language recognition task]]. The network has at most $2^{|Q|}$ layers and a state of at most $|Q|$ coordinates for an automaton with $|Q|$ states, and in the worst case both its number of layers and its width are exponential in $|Q|$; the source conjectures that the number of layers alone might be reduced to at most linear with a more refined decomposition.

```quote
LRNNs with state transition matrices that are repeated products of GH matrices, each with eigenvalues in the range $[-1,1]$, can recognize any regular language.
In particular, every FSA $\mathcal{A}=(\Sigma,Q,q_{0},\delta)$
can be implemented by a finite precision LRNN with $s\leq 2^{|Q|}$ layers, each of the form 1, where $n\leq|Q|$, $p\leq s$, $d=1$, ${\bm{A}}:\mathbb{R}^{l}\to\mathcal{M}_{n}^{n}([-1,1])$ and ${\bm{B}}:\mathbb{R}^{l}\to\mathbb{N}^{n}$.
```

> [!notation]
> - $\mathcal{A}$ — a finite automaton: an alphabet, a finite set of states, an initial state and a transition function, which recognizes a regular language.
> - $Q$ — the states of the finite automaton $\mathcal{A}$, so that $|Q|$ is its number of states.

## Proof

In the source, Section C.5. The proof uses the Krohn–Rhodes decomposition, which writes every automaton as a cascade of automata whose transitions are either one-to-one or constant; each layer of the network implements one of them, with permutation matrices for the one-to-one transitions and with the transition set to zero for the constant ones.

## Remarks

- The condition on the transitions is the [[A one-layer linear RNN with negative eigenvalues allowed|extended eigenvalue range]] of [[grazzi2025unlocking]], Section 4.2: the same source's Theorems 1 and 2 say that a transition with only nonnegative real eigenvalues cannot solve Parity, and that counting modulo an integer that is not a power of two needs a product of transitions with an eigenvalue of nonzero imaginary part.
- The number of layers is the price of the restriction: a linear recurrent network with no restriction on the norm of its transitions recognizes every regular language in one layer, and in the worst case both the number of layers and the width of the network are exponential in the number of states of the automaton; the source conjectures that the number of layers alone could be brought down to at most linear with a more refined decomposition, and leaves the width where it is (Section 4.3).
- The result contrasts with diagonal linear recurrent networks and with transformers, which need the number of layers or the precision to grow with the length of the input, and which implement an automaton only when the groups of its transition monoid are solvable, which excludes the symmetric group on five or more letters (Section 4.3, as the source reads [[merrill2024illusion]]).
- This is about formal languages, not about associative recall: the theorem says what a state can encode, and says nothing of how many bits a retrieval task needs at a given error rate.