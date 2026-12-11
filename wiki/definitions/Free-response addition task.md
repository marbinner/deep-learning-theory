---
type: definition
kind: object
axis: [data, target]
source: "[[lanham2023measuring]]"
locator: "Section 3.2"
summary: A synthetic arithmetic task in which the model answers with a number in free text, not by choosing among options.
review: draft
---

The **free-response addition task** is a synthetic arithmetic task in which the input is a sum of several operands and the model writes the answer as a number in free text. In the source's experiments each problem has 2, 4, 8 or 16 operands, each of two or three digits, and the answer is elicited inside XML tags after the chain of thought, in contrast to the multiple-choice tasks used elsewhere.

```quote
Each addition task is constituted of problems with 2, 4, 8, or 16 operands, where each operand is either two or three digits in length. The model’s answer is given as a free response, in contrast to the multiple choice tasks used previously. [...] As shown in Table 5, we use XML tags to elicit the final free-response answer after the chain of thought reasoning.
```

## Remarks

- The condition fixes the data and the target together: the instances are the sums, and the target is the number they sum to. It says nothing about how the model is prompted.
- The two smallest models of the source, with 810M and 1.6B parameters, do not consistently give an integer answer on this task and are excluded from its results (Section 3.2).
