---
type: definition
kind: procedure
summary: "Answering a problem with the answer that occurs most often among a set of sampled candidate solutions."
axis: algorithm
source: "[[wu2025inference]]"
locator: "Section 3.1"
review: draft
---

**Majority voting** is the procedure that draws a number of candidate solutions for one problem, takes the final answer of each, and returns the answer that occurs most often. It uses no reward model and no check of correctness, only the frequency of the answers among the samples, so its result depends on the model's distribution over answers.

```quote
Majority voting. In this strategy, a set of candidates are generated, and the final answer to the problem is determined by the most frequently occurring answer in all the outputs.
```

## Remarks

- The paper's weighted majority voting is the same procedure with each sample weighted by a reward model's score, and it is the variant the paper uses in its main experiments ([[wu2025inference]], Sections 3.1 and 4.1).
- The procedure compares the final answers of the samples, not the reasoning paths that precede them; the paper defines an answer as a string of at most a fixed length ([[wu2025inference]], Section 3.1).
- Majority voting is not repeated sampling: sampling produces the collection and majority voting chooses from it, so a statement about one of the two is not a statement about the other.
