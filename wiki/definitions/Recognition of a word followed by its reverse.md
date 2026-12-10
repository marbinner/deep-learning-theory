---
type: definition
kind: property
summary: A model recognizes a word followed by its reverse when it accepts exactly the strings that consist of a word, a separator and the reverse of that word.
about: "[[Computational power of recurrent networks]]"
review: draft
---

A model **recognizes a word followed by its reverse** when it accepts exactly the strings that consist of a finite word, a separator, and the reverse of that word, over an alphabet with a distinguished separator. The source writes the language $w\#w^{R}$. It is deterministic context-free: a push-down automaton recognizes it by storing the first half on its stack and comparing it with the second.

## Remarks

The language $w\#w^{R}$ is the one [[merrill2019sequential]] uses to separate LSTMs from push-down automata: an LSTM's languages are contained in the real-time log-space languages, and $w\#w^{R}$ is not among them (Theorem 3.4). The name *copy language* is sometimes used for $\{ww\}$, a different language that is context-sensitive and not deterministic context-free; this page names the source's language after its form. A model that recognizes $w\#w^{R}$ must keep a memory that grows with the input, so no finite automaton does.
