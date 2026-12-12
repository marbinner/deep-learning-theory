---
type: paper
title: "The Parallelism Tradeoff: Limitations of Log-Precision Transformers"
authors: [William Merrill, Ashish Sabharwal]
year: 2023
venue: "Transactions of the Association for Computational Linguistics"
arxiv: "2207.00729"
doi: 10.1162/tacl_a_00562
summary: Shows that transformers whose values carry logarithmic precision and whose internal functions run in logarithmic space are simulated by log-space-uniform constant-depth threshold circuits.
review: draft
---

## What it shows

- A transformer whose values all carry a number of bits logarithmic in the number of input tokens, and whose embedding, scoring and activation functions are computable in logarithmic space, is simulated by a threshold circuit of constant depth and polynomial size (Theorem 1, non-uniform). The depth depends on the number of transformer layers and on the depth of the circuit that adds the values.
- The same transformer is simulated by a log-space-uniform family of constant-depth threshold circuits, so it recognizes only languages in log-space-uniform `\mathsf{TC}^{0}` (Theorem 2 and Corollary 2.1). This is the paper's main result, and it removes the saturated-attention assumption of [[merrill2022saturated]] and allows any attention function, including softmax.
- The proof serializes a circuit, shows that any function of logarithmically many bits is computed by a depth-three circuit of polynomial size, and shows that the serialized circuit can be produced in logarithmic space; the approximate sum of polynomially many numbers of logarithmic precision is computed by a threshold circuit.
- The upper bound has consequences under standard complexity conjectures: if log-space-uniform `\mathsf{TC}^{0}` differs from `\mathsf{P}`, a log-precision transformer cannot exactly solve linear equalities or universal context-free recognition, and under further conjectures it cannot solve satisfiability or compute the permanent (Section 2).
- On the lower-bound side, a transformer of depth twice that of a threshold circuit, with fractional positional embeddings, saturated attention and thresholded linear pooling, evaluates any threshold circuit of that depth that is serialized in its input (Lemma 3 and Theorem 3), so transformers can follow any `\mathsf{TC}^{0}` instruction description (Corollary 3.1).

## Limits

- The consequences of the bound for hard problems are asymptotic in the input length: they apply for large enough input length, and a transformer may solve such a problem when the input length is small (Section 2).
- The model is an encoder that classifies a string; the paper says its results extend to multi-class classification and to next-token prediction, but a decoder that conditions on its own previous output is outside the setup.
- The precision is logarithmic in the number of input tokens; a transformer with a fixed number of bits is a special case of the model, since a constant is at most logarithmic in the input length (Section 4.5).
- The upper bound is uniform `\mathsf{TC}^{0}`, and the paper does not prove that it is tight: it constructs transformers that evaluate `\mathsf{TC}^{0}` circuits given as input, not transformers that recognize every `\mathsf{TC}^{0}` language on their own.
- Expressive power is not learnability: the paper's constructions are weights that some transformer has, and the paper says nothing about whether training finds them.
