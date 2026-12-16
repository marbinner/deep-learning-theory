---
type: assumption
summary: "Training uses vanilla SGD with a fixed learning rate of 0.1, batch size 16 and early stopping with a maximum of 20 epochs."
axis: algorithm
source: "[[zhang2022feature]]"
locator: "Appendix B.5"
review: draft
---

Training uses vanilla stochastic gradient descent with a fixed learning rate of 0.1, batch size 16 and early stopping with a maximum of 20 epochs, the baseline optimization configuration that the source uses for its experiments.

```quote
The conclusion is that using vanilla SGD with a large learning rate and small batch size performs best for both representation learning and reducing forgetting. The best training hyper-parameters we found on Split-TinyImageNet are: Optimizer: SGD Learning rate: 0.1 (fixed) Batch size: 16 Early-stop with a maximum of 20 epochs which we use for all other datasets as well. This is used as a baseline configuration for all other experiments in this paper.
```

## Remarks

The source states this optimization configuration in Appendix B.5 and applies it as a baseline for the other experiments in the paper; the loss function and initialization are not reported there.
