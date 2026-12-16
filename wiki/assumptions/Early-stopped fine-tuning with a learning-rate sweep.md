---
type: assumption
summary: Fine-tuning on target data uses Adam or SGD with a sweep of learning rates, early stopping on held-out target accuracy and three seeds.
axis: algorithm
source: "[[lee2022surgical]]"
locator: "Section 2.1 and Appendix A.4"
review: draft
---

Fine-tuning optimizes the loss on the labeled target data with a sweep over learning rates and early stopping according to accuracy on a held-out subset of target data, and each result is reported over three random seeds. The main text uses [[Adam]]; Appendix A.4 uses [[Stochastic gradient descent (definition)|stochastic gradient descent]] with cosine annealing and a batch size of 32 for Camelyon17 and FMoW, and [[Adam]] with dataset-specific learning rates for the other tasks, with weight decay of 0.0001 except for Living-17 and Entity-30, which use none.

```quote
We fine-tune with the Adam optimizer, sweeping over $3$ learning rates. We choose the best hyperpameters and early stop based on accuracy on held-out target data. We report results across $3$ seeds for all experiments. See Section A.4 for more fine-tuning details.
```

## Remarks

- The learning rates, epoch counts, weight decays and optimizer exceptions are listed in Appendix A.4 of the source.
- The source does not name the classification loss function in the main text or Appendix A.4; the parameters are selected by held-out target accuracy.
