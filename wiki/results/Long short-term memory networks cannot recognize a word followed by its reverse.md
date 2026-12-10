---
type: result
summary: Under real-time bounded-precision asymptotic acceptance, the languages an LSTM accepts are contained in the real-time log-space languages, so it cannot recognize a word followed by its reverse.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2019sequential]]"
locator: "Theorem 3.4 and the sentence after it"
assumes: ["[[Real-time recurrent computation]]", "[[Bounded-precision state]]", "[[Asymptotic acceptance]]"]
independent-of: ["data", "target", "initialization", "objective"]
excludes: ["[[Recognition of a word followed by its reverse]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Under [[real-time recurrent computation]], [[bounded-precision state]] and [[asymptotic acceptance]], every language an LSTM accepts is a real-time log-space language. The source draws the consequence that an LSTM cannot recognize the language $w\#w^{R}$, whose strings are a word, a separator and the reverse of the word.

```quote
Asymptotically, LSTMs are not powerful enough to model even the deterministic context-free language $w\#w^{R}$.
```

## Proof

In the source, Theorem 3.4. The source states the containment without a proof in the main text; it rests on the state-complexity construction of Theorem 3.3, and the source then states the consequence for $w\#w^{R}$.

## Remarks

The source calls the containment a "very tight upper bound" and says that the asymptotic expressiveness of the LSTM falls between the simplified and the general counter languages. The result rules out $w\#w^{R}$, one deterministic context-free language; it does not say that an LSTM cannot recognize any context-free language, and it does not say which ones it can.
