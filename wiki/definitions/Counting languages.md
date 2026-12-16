---
type: definition
kind: object
summary: The formal languages of strings of the form a to the n b to the n and a to the n b to the n c to the n, used as counting tasks for recurrent networks.
axis: [data, target]
source: "[[weiss2018practical]]"
locator: "Section 2 and Section 5"
review: draft
---

The **counting languages** are the formal languages of strings that consist of one symbol repeated a number of times, followed by a second symbol repeated the same number of times, and, for the three-block language, a third symbol repeated the same number of times. The task is to accept the strings in the language and reject the others. Both languages require a count that grows with the string, so no finite automaton recognizes either; the two-block language is context-free and the three-block language is context-sensitive, as the source says: real-time counting machines recognize at least one context-free language ($a^{n}b^{n}$) and at least one context-sensitive one ($a^{n}b^{n}c^{n}$).

```quote
In particular, real-time counting languages cut across the traditional Chomsky hierarchy: real-time k-counter machines can recognize at least one context-free language ($a^{n}b^{n}$), and at least one context-sensitive one ($a^{n}b^{n}c^{n}$). [...] We train 10-dimension, 1-layer LSTM and GRU networks to recognize $a^{n}b^{n}$ and $a^{n}b^{n}c^{n}$. For $a^{n}b^{n}$ the training samples went up to $n=100$ and for $a^{n}b^{n}c^{n}$ up to $n=50$.
```

> [!notation]
> - $a$, $c$ — the symbols of the two block languages: the source writes them as these letters in its example languages $a^{n}b^{n}$ and $a^{n}b^{n}c^{n}$ ($b$ is the middle symbol of each, a reserved wiki symbol for the bias, so it stands in the formulas as the source's `b`).

## Remarks

The paper generates positive examples by sampling the count and negative examples by sampling two or three independent counts and requiring that at least one differs (Section 5). The training ranges above are the ones the paper uses; a statement that assumes this definition gives its own ranges when they differ. The definition is a condition on both the data and the target because the language fixes the inputs and the correct answer at once.
