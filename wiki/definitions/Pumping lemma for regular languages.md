---
type: definition
kind: property
summary: The property of a regular language that every sufficiently long word has a middle section that can be repeated any number of times and stays in the language.
source: "[[wingbrant2019regular]]"
locator: "Theorem 25"
review: draft
---

A regular language has the **pumping property** when every sufficiently long word of the language can be split into three parts, a prefix, a non-empty middle and a suffix, in such a way that the middle can be repeated any number of times — including zero — and every resulting word is still in the language. The **pumping lemma for regular languages** states that every regular language has this property, and it is used to prove that a language is not regular by showing that no split has it.

```quote
Let $R$ be a regular language, then there exists an integer $p\geq 1$, called the pumping length, depending only on $R$ such that every string $r\in R$ with $|r|\geq p$ can be written as $r=stu$ satisfying the conditions: $|t|\geq 1$, $|st|\leq p$, and $st^{n}u\in R$ for all $n\in\mathbb{N}$.
```

> [!notation]
> - $a$, $c$ — the symbols of the block languages $a^{n}b^{n}$ and $a^{n}b^{n}c^{n}$, as the counting experiments of [[weiss2018practical]] write them.

## Remarks

- The lemma is a necessary but not sufficient condition for regularity: the source proves it from the fact that a regular language has finitely many derivatives, and the converse fails ([[Computational power of recurrent networks]] states the lower bounds for finite-state networks by the same argument).
- The language $\{0^{k}1^{k}~|~k>0\}$ fails the property: any split of a word $0^{p}1^{p}$ with the middle inside the first $p$ letters has a middle of only $0$s, and repeating it once gives more $0$s than $1$s, which is not in the language. So no finite automaton accepts it, and it is context-free but not regular.
- The lemma is the classical proof of the non-regularity of the counting languages, and it is the shape of the lower bounds that the expressivity results of [[Computational power of recurrent networks]] state for networks with finite state. The counting experiments of [[weiss2018practical]] measure something else — what trained networks reach on the counting languages: a 10-dimensional LSTM trained on $a^{n}b^{n}$ generalizes beyond its training lengths, while a GRU of the same size does not ([[Finite-precision LSTMs learn to count beyond their training range]]). The paper reports the experiment as evidence for its own theorems; it does not mention the pumping lemma, and the experiment does not measure the lemma's separation.