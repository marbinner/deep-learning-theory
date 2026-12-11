---
type: definition
kind: object
axis: [data, target]
source: "[[pfau2024thinking]]"
locator: "Section 3.2"
summary: A synthetic task in which the input is a list of numbers whose transformation is specified only in the final token, and the answer is the number of pairs that sum to zero modulo 10.
review: draft
---

The **2SUM-Transform task** is a synthetic task in which the input is a list of numbers and the answer is the number of pairs of distinct numbers that sum to zero modulo 10, but the transformation that makes the numbers comparable is specified only in the final token of the input. Leaving the input under-defined until that token prevents the model from computing over the input tokens in a single forward pass.

```quote
A secondary, simpler task which involves matching pairs of inputs (summing to zero), but in which we obfuscate the input tokens by applying a transformation only specified in the final token of the input sequence. Leaving the input under-defined until this final transform token prevents in-place computation over input tokens forward passes.
```

## Remarks

- The condition fixes the data and the target together: the instances are the lists with their final transform token, and the target is the number of pairs of numbers that sum to zero modulo 10. It says nothing about how the instances are presented to the model.
- In the source's experiments the answer is a count and the loss is binary cross-entropy (Section 3.2).
