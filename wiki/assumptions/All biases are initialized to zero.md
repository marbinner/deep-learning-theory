---
type: assumption
summary: Every bias term of the network is initialized to zero.
axis: initialization
source: "[[wang2023plateau]]"
locator: "Section 3"
review: draft
---

Every bias term of the network, including the output-layer bias vector, is initialized to zero at the start of training.

```quote
For the biases, we initialize them as zeros
```

## Remarks

- This is the bias initialization of [[wang2023plateau]], Section 3, used for the plateau theorem and the experiments of the paper.
