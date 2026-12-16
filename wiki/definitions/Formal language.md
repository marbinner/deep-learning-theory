---
type: definition
kind: object
summary: "A set of finite words over a finite alphabet: the object that an automaton recognizes and that a sequence model is measured against."
axis: [data, target]
source: "[[deletang2023neural]]"
locator: "Section 3, Formal language"
uses: ["[[Formal-language recognition task]]"]
review: draft
---

A **formal language** is a set of words, each a finite string of symbols drawn from a fixed finite set called an alphabet. The set of all finite words over an alphabet is the largest language over it; a language names which of those words count.

```quote
A formal language $L$ is a set of words, where each word is a finite string of symbols drawn from a finite alphabet $\Sigma$.
```

> [!notation]
> - $\mathcal{A}$ — the alphabet: the finite set of symbols that the words are built from.

## Remarks

- The source writes the language as `L` and the alphabet as `\Sigma`; this wiki reserves $L$ for the depth and $\Sigma$ for the covariance matrix, and this page writes the language in upright `L` and the alphabet $\mathcal{A}$, as [[Formal languages and automata]] declares.
- The words of the language are its well-formed words; the alphabet is the vocabulary the words are built from. The definition is purely set-theoretic: it says nothing about how the language is described, and a language given by rules, as the classes of the [[Chomsky hierarchy]] are, is one language among all of them.
- A language is *recognized* by a machine when the machine accepts exactly its words and rejects every other word. This is the task that the results on sequence models in this wiki are about, in the sense of [[Formal-language recognition task]].