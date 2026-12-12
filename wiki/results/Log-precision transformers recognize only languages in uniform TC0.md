---
type: result
summary: A transformer with values of logarithmic precision and internal functions computable in logarithmic space is simulated by a log-space-uniform constant-depth threshold circuit family, so it lies in uniform TC0.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2023parallelism]]"
locator: "Theorem 2 and Corollary 2.1"
assumes: ["[[Bounded-precision state]]", "[[Internal functions computable in logarithmic space]]", "[[Constant depth as the input length grows]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Circuit complexity of transformers]]"]
review: draft
---

Let a transformer be given whose values, and the outputs of whose intermediate operations, all carry a number of bits logarithmic in the input length ([[Bounded-precision state]]), and whose embedding, scoring and activation functions are computable in space logarithmic in the input length ([[Internal functions computable in logarithmic space]]). This is the source's log-precision condition: every value and every operation carries a number of bits of order the logarithm of the input length, and every internal function is computed by a Turing machine that uses a space of that order. Let the depth be fixed while the input length grows ([[Constant depth as the input length grows]]), and let the transformer decide membership of words in a formal language ([[Formal-language recognition task]]). Then a log-space-uniform family of threshold circuits of constant depth and polynomial size simulates the transformer, so the language it recognizes lies in log-space-uniform [[TC0]]. The attention function may be any function of the values, including the softmax of a standard transformer.

```quote
Any $c\log n$-precision depth-$d$ transformer operating on inputs in $\Sigma^{n}$ can be simulated by a logspace-uniform threshold circuit family of depth $3+(9+2d_{\oplus})d$.
```

## Proof

Theorem 2 and Corollary 2.1 of [[merrill2023parallelism]]. The proof inducts over the layers of the transformer and shows that a Turing machine using logarithmic space maps the input length to a serialized threshold circuit that computes the layer at that length. Lemma 1 gives a depth-three circuit of polynomial size for any function of logarithmically many bits, Lemma 2 makes the same construction uniform, and the approximate sum of a polynomial number of values of logarithmic precision is computed by a threshold circuit. The depth of the resulting circuit is constant because the depth of the transformer and the depth of the addition circuits are constant, and Corollary 2.1 reads off the containment in uniform [[TC0]].

## Remarks

- The result removes the saturated-attention assumption of [[merrill2022saturated]] and allows any attention function, including softmax; what replaces it is the logarithmic precision of every value and the logarithmic space of the internal functions.
- The bound is uniform, so it can be compared with standard complexity classes. The source derives that a log-precision transformer cannot exactly solve linear equalities or universal context-free recognition unless log-space-uniform [[TC0]] equals P, and that it cannot solve satisfiability or compute the permanent under the corresponding further conjectures (Section 2).
- The negative consequences of the result are asymptotic in the input length: they apply for large enough input length, and a log-precision transformer may solve a harder problem when the input length is small (Section 2).
- It is an upper bound and is not known to be tight. The source constructs a transformer of depth twice the depth of a threshold circuit that evaluates any such circuit given as part of its input (Lemma 3 and Theorem 3), so transformers can follow a $\mathsf{TC}^{0}$ instruction, but this does not show that they recognize every language in uniform [[TC0]] on their own.
- The model is an encoder that classifies a string; the source says its results extend to multi-class classification and to next-token prediction, but a decoder that conditions on its own previous output is outside the setup.
- The result says nothing about what training finds: the simulated transformer is any transformer with the stated precision, and its weights are given, not learned.
