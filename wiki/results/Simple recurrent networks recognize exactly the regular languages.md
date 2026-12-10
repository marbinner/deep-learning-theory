---
type: result
summary: A simple recurrent network, read in real time with bounded precision and weights scaled to infinity, accepts exactly the regular languages.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2019sequential]]"
locator: "Theorem 3.2"
assumes: ["[[Real-time recurrent computation]]", "[[Bounded-precision state]]", "[[Asymptotic acceptance]]"]
independent-of: ["data", "target", "initialization", "objective"]
shows: ["[[Finite-state computation]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Let a simple recurrent network be an Elman network, whose hidden state is updated by a $\tanh$ applied to an affine function of the current input and the previous state. Under [[real-time recurrent computation]], [[bounded-precision state]] and [[asymptotic acceptance]], the languages such a network accepts are exactly the regular languages: every regular language is accepted by some simple recurrent network, and every language it accepts is regular.

```quote
Let $L(\mathrm{SRN})$ denote the languages acceptable by an SRN, and $\mathrm{RL}$ the regular languages. Then,

$$L(\mathrm{SRN})=\mathrm{RL}.$$

This characterization is quite diminished compared to Turing completeness.
```

## Proof

In the source, Theorem 3.2. The upper bound follows from the $O(1)$ state complexity of Theorem 3.1; the other direction is Lemma B.1, which constructs a simple recurrent network for an arbitrary regular language.

## Remarks

The result is about asymptotic acceptance with the weights scaled to infinity, not about a trained network. The source calls the characterization "quite diminished compared to Turing completeness" and contrasts it with the LSTM, which it shows is strictly more powerful than a finite-state machine.
