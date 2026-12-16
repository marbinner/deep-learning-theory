---
type: paper
title: "Unlocking State-Tracking in Linear RNNs Through Negative Eigenvalues"
authors: ["Riccardo Grazzi", "Julien Siems", "Arber Zela", "Jörg K. H. Franke", "Frank Hutter", "Massimiliano Pontil"]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2411.12537"
summary: Proves that a finite-precision linear recurrent network with nonnegative real eigenvalues cannot solve Parity at arbitrary lengths, and that Householder products with eigenvalues in the unit interval recognize every regular language.
review: draft
---

## What it shows

- **Parity needs a transition with an eigenvalue that is not a nonnegative real** (Theorem 1). A finite-precision linear recurrent network with finitely many layers can solve parity for arbitrary input lengths, in particular recognize the strings that repeat the token $1$, only if in at least one layer there is an input whose transition matrix has an eigenvalue that is not a nonnegative real number. The proof is the core idea of [[sarrof2024expressive]], Theorem 2, carried to non-diagonal transitions: on a run of ones the state becomes constant in finite precision when the eigenvalues do not meet the condition.
- **Counting modulo an integer needs a non-real eigenvalue** (Theorem 2). Counting modulo $m$, for $m$ not a power of two, needs a product of the transitions of one layer to have an eigenvalue with nonzero imaginary part; diagonal or triangular transitions with real entries cannot do it, whatever their sign.
- **The eigenvalue range can be widened without losing stability** (Section 4.2). Mapping a gate with entries in $[0,1]$ to twice the entry minus one gives transitions with eigenvalues in $[-1,1]$, and the norm of the transition stays at most one, so the recurrence remains stable at long sequence lengths. The modification applies to the diagonal transitions of Mamba, Mamba-2 and gated linear attention and to the generalized Householder transitions of DeltaNet. The paper adds that the modification "is not directly compatible" with the numerical technique of the models that compute repeated products of their positive transitions in log space, early tests of the chunkwise form of gated linear attention degraded, and the experiments are therefore on Mamba and DeltaNet (Limitations, and Appendix E.4).
- **Products of generalized Householder matrices are much more expressive** (Proposition 1, Theorem 3, Theorem 4). A linear recurrent network whose transitions are repeated products of generalized Householder matrices with eigenvalues in $[-1,1]$ recognizes every regular language, with a number of layers at most exponential in the number of states of the automaton and a state of at most that many coordinates; the one-layer case solves the word problem of the symmetric group on $n$ letters with $n-1$ heads.
- **The experiments follow the theory** (Sections 5.1 and 5.2). On Parity and on modular arithmetic, the models with the extended eigenvalue range solve what the diagonal models of the same size do not; the paper notes that its theory covers the regular of the two arithmetics and not the one with brackets, which is context-free. On the word problems, one layer of DeltaNet with the extended range learns the whole task when the inputs are only swaps, and extending the range still helps when three-element permutations are added; the paper also reports that Mamba performs poorly on all setups, with and without the extension.

## Limits

- The theorems are about finite-precision recognition of formal languages and group word problems, not about a retrieval task and not about a state size in bits.
- The bound on the number of layers is exponential in the number of states of the automaton in the worst case, and the source conjectures it could be brought down to at most linear with a more refined decomposition (Section 4.3).
- The experiments are at small sizes on synthetic tasks and on language modelling, and the paper's own comparison table records which of its results need which condition on the transitions.
- The first version is of November 2024; the version read here carries the corrections that its comments list, of March 2025.