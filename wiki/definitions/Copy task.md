---
type: definition
kind: object
summary: "The task of reproducing an input string after a copy token, over strings drawn uniformly from a dictionary."
axis: [data, target]
source: "[[jelassi2024repeat]]"
locator: "Section 2.1, The copy task"
review: draft
---

The **copy task** over a dictionary of tokens is the sequence-to-sequence task whose input is a beginning-of-sequence token, a string of tokens and a copy token, and whose target is the same string. The copy distribution draws the string uniformly from the tokens other than the two special ones. The error of a model is the probability that its first tokens generated after the copy token differ from the string. The task is a condition on both the data and the target, because it fixes the distribution of the inputs and the output that is correct for each.

```quote
To define the copy task, we add two special tokens to ${\mathbb{D}}$: (1) beginning-of-sequence token, denoted $\left\langle{\tiny\textsc{BOS}}\right\rangle$, and (2) copy token, denoted $\left\langle{\tiny\textsc{COPY}}\right\rangle$. So now $|{\mathbb{D}}|=D+2$.
```

## Remarks

- The source studies copying of the input and not copying of training data (Section 1, footnote 2).
- The special tokens are excluded from the uniform draw of the string, so a string never contains them (Section 2.1).
- The error is string-level: a single wrong token counts as an error (Section 2.1).
- The source writes the dictionary as `\mathbb{D}`, its size as `D` and the length of the string as `L`; this note avoids the letters because the wiki uses them for other things.
