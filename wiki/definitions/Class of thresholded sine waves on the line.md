---
type: definition
kind: object
axis: architecture
summary: The binary functions on the line whose label is the sign of a sine wave, with one real parameter, its frequency.
source: "[[vonluxburg2008statistical]]"
locator: "Section 10"
review: draft
---

The **class of thresholded sine waves on the line** is the class that the source names: "the class of thresholded sine waves on $\mathbb{R}$, parameterized by a single real frequency parameter". Read as binary functions, its members are $x \mapsto \operatorname{sgn}(\sin(\omega x))$ for a frequency $\omega \in \mathbb{R}$; the source names the class and its one parameter but writes no formula for it.

> [!notation]
> - $\omega$ — the frequency of a sine wave.
> - $\operatorname{sgn}$ — the sign of a real number, with $\operatorname{sgn}(0) = +1$: $+1$ if it is non-negative and $-1$ if it is negative.

## Remarks

- The source states the class in Section 10 in the sentence that also states its infinite VC dimension, so the note has no passage that defines it and no `quote` block; the class is named and its single parameter is described there.
- The class is a function class, so it is a condition on the `architecture` part of the setup; a result about it names this definition in `assumes`.
- The source names the class as an example of a class whose number of parameters does not measure its capacity: it has one parameter and infinite VC dimension.
