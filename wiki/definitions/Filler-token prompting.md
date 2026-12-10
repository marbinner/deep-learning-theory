---
type: definition
kind: procedure
axis: algorithm
source: "[[pfau2024thinking]]"
locator: "Section 3.1"
summary: The model is given a run of uninformative tokens between the input and the answer in place of a chain of thought, in training and at test.
review: draft
---

**Filler-token prompting** is the procedure in which the intermediate tokens between the input and the answer are uninformative, such as a run of dots, in place of a chain of thought. The tokens carry no label and no intermediate value of the task: they are a repeated punctuation token, or the input repeated back. Whatever the model computes over them is carried in their hidden states. In the source's experiments the filler sequences are part of the training data as well as of the test sequence, and the model is trained by next-token prediction on a mixture of filler sequences and chain-of-thought sequences.

```quote
Filler These sequences use “. . .”, repeated dots, as intermediate tokens e.g. “A05 B75 C22 D13 : . . . . . . . . . . . . ANS True”. These tokens correspond one-to-one with the chain-of-thought tokens below. Each dot is a separate token for a total of $n^{2}$ intermediate tokens.
```

## Remarks

- The condition is on the algorithm: it fixes what the model reads between the input and the answer, and says nothing about the question.
- The test of [[lanham2023measuring]] is the case of the same procedure at test time, where filler tokens replace a chain the model was not trained on: it measures accuracy with the filler against accuracy with the chain (Section 2.5).
- [[pfau2024thinking]] train the model on filler sequences, so the filler tokens there are part of the setup and not an intervention on a chain that exists (Sections 3.1 and 4.1).