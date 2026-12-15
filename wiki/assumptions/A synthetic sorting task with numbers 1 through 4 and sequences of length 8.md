---
type: assumption
summary: The sequence experiments train on the synthetic sorting task with sequences of numbers from 1 through 4 of length 8, returning the numbers in sorted order.
axis: [data, target]
source: "[[cohen2025understanding]]"
locator: "Appendix B.3"
review: draft
---

The sequence architectures in the central flow experiments train on the synthetic sorting task described in Karpathy (2020): the network is fed a sequence of numbers and must return the numbers in sorted order. The numbers are 1 through 4, the sequences have length 8, and the training set has 1,000 examples, except for Mamba, where it has 250.

```quote
We test the sequence architectures on the synthetic sorting task described in Karpathy (2020). The network is fed a sequence of numbers and is then tasked (via a language modeling loss) with returning these numbers in sorted order. We used numbers 1 through 4, and sequences of length 8. The size of the training datraset was usually 1,000 (except for Mamba, where it was 250).
```

## Remarks

- The source fixes both the input distribution and the target rule of the task: a sequence and its sorted order.
- The source writes of the training data set that it was usually 1,000 examples, except for Mamba, where it was 250.
