---
type: result
summary: "A two-layer state space model at finite precision predicts the Flip Flop language at every input length, a task on which the transformer constructions the source cites do not length-generalize."
rigor: proved
kind: theorem
provenance: published
source: "[[sarrof2024expressive]]"
locator: "Theorem 3.1"
assumes: ["[[State space model layer]]", "[[Fixed-precision arithmetic]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm, regime]
about: ["[[Expressivity of state space models]]", "[[Memory for selective recall]]"]
review: draft
---

There is a stack of two [[state space model layer|state space model layers]] that is held to [[fixed-precision arithmetic]] and predictively models the Flip Flop language at every input length, in the sense of a [[formal-language recognition task]]. In that language the input alternates an instruction, which is a read, a write or an ignore, with a bit; after a read instruction the next bit must equal the bit that followed the last write instruction.

```quote
SSMs, similar to traditional RNNs can easily represent Flip Flop at arbitrary input lengths and thus avoid a failure mode of self attention:
[...]
There is a two-layer SSM that predictively models $\mathcal{L}_{FF}$ at all lengths, at finite precision.
```

## Proof

In the source, Appendix B.1, with the construction drawn in Figure 3. In the first layer the gate is zero on an instruction token and one on a data bit, so the layer records the last instruction and forwards the current bit; the second layer sets its gate to overwrite the state with the current bit when the preceding token was a write, and to pass the state through otherwise. The output of the two layers therefore always contains the last instruction and the bit that followed it.

## Remarks

- The result is existential: it exhibits a model with the right weights, and says nothing about whether training finds it. The source checks that Mamba learns the task in its experiments (Section 4), with a small one-layer Mamba of the default configuration; the trained model is not the two-layer construction, and the source hypothesizes that the local convolution of Mamba replaces the lower layer of the construction (Remark B.19). That model reached zero error on both validation sets after about 1,400 training steps, against 500 steps for the LSTM the source cites (footnote 4, Figure 6).
- Transformers can represent Flip Flop, but the known constructions are not length-generalizing, which the source confirms empirically for the transformer of Liu et al. 2023 (Section 3.1).
- The language is star-free, so [[A state space model with a nonnegative gate models exactly the star-free regular languages|the characterization]] also guarantees a model of it; the point of this theorem is that two layers suffice, at finite precision.
