---
type: result
summary: "No state space model whose gate is nonnegative recognizes Parity at arbitrary input lengths at finite precision, and Mamba is such a model."
rigor: proved
kind: theorem
provenance: published
source: "[[sarrof2024expressive]]"
locator: "Theorem 3.2"
assumes: ["[[State space model layer]]", "[[Nonnegative gate]]", "[[Fixed-precision arithmetic]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]"]
review: draft
---

Let a [[state space model layer]] satisfy the [[nonnegative gate]] condition and be held to [[fixed-precision arithmetic]], and let its layer-wise operations be linear or built from the gated linear unit or its SwiGLU variant. Then no stack of such layers recognizes the language Parity — the strings with an even number of ones — at every input length, in the sense of a [[formal-language recognition task]]. The result applies to Mamba, whose gate is nonnegative.

```quote
No SSM satisfying nonnegative can recognize PARITY at arbitrary input lengths with finite precision. In particular, this applies to Mamba.
```

## Proof

In the source, Appendix B.2. The proof examines inputs that are one symbol repeated, and shows that the activations at the last position converge as the number of repetitions grows, so they cannot encode its parity; the argument uses the requirement on the layer-wise operations, which the source states in Remark B.15.

## Remarks

- The condition on the layer-wise operations is the source's Remark B.15: linear maps or GLU and SwiGLU, as in Mamba. The theorem in the paper's main text states the nonnegative condition alone and points to that remark.
- A gate that may be negative recognizes Parity with one state dimension: Figure 2 sets the gate to minus one on a one and to one otherwise, so the sign of the state gives the parity. The sentence of Section 3.2 gives `A(e_0)=0` instead, which resets the state on a zero and so does not preserve the parity; the construction that recognizes the language is the one the figure draws.
- The same conclusion holds for a time-invariant model without the nonnegative condition, at least when its coefficients have rational angles in the complex plane (Theorem B.13).
- The result is about recognition at every input length. A model of bounded length can recognize Parity, and the theorem does not say that a trained model fails on the lengths it was trained on.
