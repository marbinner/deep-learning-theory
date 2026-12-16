---
type: assumption
summary: The graph-level experiment trains the GNP models with RMSprop and the baselines with Adam or RMSprop, selecting hyperparameters by validation loss.
axis: algorithm
source: "[[ko2021learning]]"
locator: "Section 4.2 and Appendix B"
review: draft
---

The graph-level experiment trains every model for $200$ epochs (Section 4.2). It trains all models with GNP using RMSprop and additionally tries Adam with its default parameters (0.9, 0.999), Adam with parameters (0.5, 0.999), and RMSprop for the baseline models, with norm clipping; it performs a grid search over learning rates and norm clipping weights and selects the combination that minimizes the validation loss (Appendix B and Table 7).

```quote
We performed a grid search to find the combination of hyperparameters that minimize the validation loss.
In all experiments, we used the RMSprop optimizer (Tieleman & Hinton, 2012) to train all models with GNP, and for all baseline models, we additionally considered the Adam optimizer (Kingma & Ba, 2015) with default parameters (i.e., $\beta=(0.9,0.999)$) and $\beta=(0.5,0.999)$.
```

## Remarks

- The source uses mean squared error as the training and validation loss for these models unless otherwise stated (Appendix B), which is [[Squared loss]] on the training set.
- The chosen hyperparameters are those of the validation set, not the test set; the test graphs are larger than the graphs seen in training, as [[Training graphs of 20 to 30 nodes and test graphs of 50 to 100 nodes]] records.
