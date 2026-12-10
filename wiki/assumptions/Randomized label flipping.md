---
type: assumption
summary: Each training label is replaced by another label with a fixed probability, the noise level of the training sample.
axis: target
source: "[[damian2021label]]"
locator: "Section 4"
review: draft
---

Each training label is replaced by another label with a fixed probability, the **noise level**. A label that is replaced is given a different label from the one it had. The test labels are left as they are.

```quote
The experiments were conducted with randomized label flipping with probability $0.2$ (see Appendix E for the extension of Theorem 1 to classification with label flipping), cross entropy loss, and batch size 256.
```

## Remarks

- The source writes the noise level as `0.2`; the note keeps it general and the statement that uses the condition gives its value.
- The source does not say how the replacement label is drawn among the other classes. This note therefore does not assume that it is drawn uniformly.
- [[Uniform label noise]] is the stronger condition in which the replacement is drawn uniformly from the incorrect classes. [[Randomised training labels]] is a different condition, in which a fraction of labels is replaced by arbitrary random labels in an experiment on the posterior of a trained network.