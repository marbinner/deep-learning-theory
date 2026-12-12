---
type: assumption
summary: "The target is the answer to an arithmetic task, written as a string of one to five digits."
axis: target
source: "[[schaeffer2023emergent]]"
locator: "Section 3"
review: draft
---

The target is the answer to the arithmetic task, written as a string of one to five digits: the number that the model is asked to produce.

```quote
We also observe that under Token Edit Distance, increasing the length of the target string from 1 to 5 predictably decreases the family’s performance in an approximately quasilinear manner, confirming the first half of our third prediction.
```

## Remarks

The condition fixes the format of the target, not the task or the metric: the target is a digit string and its length is varied from one to five. The paper reports the accuracy and the token edit distance of the same outputs, and the token edit distance also measures the distance between the produced and target strings.
