---
type: paper
title: "The Expressive Capacity of State Space Models: A Formal Language Perspective"
authors: [Yash Sarrof, Yana Veitsman, Michael Hahn]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2405.17394"
doi: "10.52202/079017-1304"
summary: Characterizes the regular languages that state space models with nonnegative gates can model as exactly the star-free languages, proves they cannot recognize Parity, and shows they model bounded-depth Dyck languages and unbounded counters.
review: draft
---

## What it shows

- A two-layer state space model predictively models the Flip Flop language at all input lengths at finite precision (Theorem 3.1), a task on which the transformer constructions the paper cites are not length-generalizing.
- No state space model whose gate is nonnegative recognizes Parity at arbitrary input lengths at finite precision (Theorem 3.2); this covers Mamba, whose gate is nonnegative.
- For a regular language, the following are equivalent: a state space model with a nonnegative gate predictively models it at all input lengths at finite precision, and the language is star-free (Theorem 3.4). The characterization is decidable.
- State space models predictively model the counter languages Dyck-1, Shuffle-Dyck, the language of Boolean expressions, and the languages of one symbol repeated as many times as a second, a third and a fourth (Theorem 3.5), using unboundedly large state entries rather than finite precision.
- A two-layer state space model whose width is of the order of the depth times the logarithm of the number of bracket types predicts bounded-depth Dyck at all input lengths (Theorem 3.6).
- In experiments, Mamba learns all star-free languages in a suite of 27 with strong length generalization and performs poorly on non-star-free ones, as Theorem 3.4 predicts (Section 4, Figure 5).

## Limits

- The negative results are about recognition at arbitrary lengths and finite precision; the positive results about predictive modeling. The paper notes that the two coincide for the regular languages it characterizes.
- Theorem 3.2 requires the layer-wise operations to be linear or based on GLU or SwiGLU, as in Mamba (Remark B.15).
- The constructions for the counter languages use unbounded state values, and the paper says their length generalization lags behind the finite-state constructions (Section 3.4).
- The results are about representability, not about what training finds; the paper verifies only that Mamba can learn the positive constructions.
