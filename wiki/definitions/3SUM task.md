---
type: definition
kind: object
axis: [data, target]
source: "[[pfau2024thinking]]"
locator: "Section 3.1"
summary: A synthetic task in which the input is a list of vectors modulo ten and the answer is whether three distinct vectors sum to zero.
review: draft
---

The **3SUM task** is a synthetic task whose input is a list of vectors, each with entries modulo ten, and whose answer is whether three distinct vectors among them sum to the zero vector modulo ten. The length of the list is the length of the instance. The answer is one of two classes, so a model answers it with a token that names the class; in the experiments the vectors are passed to the model as multi-hot embedding vectors through a learned linear layer, and the intermediate and answer tokens as one-hot tokens.

```quote
Formally the 3SUM task statement is: Given $[x_{0},\ldots,x_{n}]$, $x_{i}\in\mathbb{Z}_{10}^{d}$ as input, predict whether the statement

$$\exists x_{i},\exists x_{j},\exists x_{k}:x_{i}+x_{j}+x_{k}=\textbf{0}\mod 10$$

is true. Indices i,j,k must be distinct.
```

## Remarks

- The condition fixes the data and the target together: the instances are the lists of vectors, and the answer is computed from them by the rule above. It says nothing about how the instances are presented to the model.
- The task is in the class that a single forward pass of a transformer may not express, because it has quantifier depth greater than two, and it is parallelizable, so it is a candidate for computation in the intermediate tokens ([[pfau2024thinking]], Sections 2 and 3).
- A brute-force solution considers every triple of vectors, which is cubic in the length of the instance; the chain of thought that [[pfau2024thinking]] write reduces the task to a sequence of pair sums, which is quadratic (Section 3.1).