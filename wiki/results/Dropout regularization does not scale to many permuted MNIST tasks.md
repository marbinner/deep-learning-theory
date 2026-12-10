---
type: result
summary: Stochastic gradient descent with dropout regularization alone does not scale to many permuted MNIST tasks, while elastic weight consolidation learns a large number of them in sequence with only modest growth in the error rates.
rigor: empirical
provenance: published
source: "[[kirkpatrick2017overcoming]]"
locator: "Section 2.1, Figure 2B"
assumes: ["[[Permuted MNIST]]", "[[Stochastic gradient descent (definition)]]"]
about: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective, regime]
review: draft
---

[[kirkpatrick2017overcoming]] compared traditional dropout regularization with elastic weight consolidation on [[permuted MNIST]] tasks, using a similar cross-validated hyperparameter search to the earlier work it follows. Stochastic gradient descent with dropout regularization alone is limited and does not scale to more tasks: the average performance across all tasks falls as the number of tasks grows. In contrast, elastic weight consolidation allows a large number of tasks to be learned in sequence, with only modest growth in the error rates.

```quote
We find that stochastic gradient descent with dropout regularization alone is limited, and that it does not scale to more tasks (Figure 2B). In contrast, EWC allows a large number of tasks to be learned in sequence, with only modest growth in the error rates.
```

## Method

The tasks are [[permuted MNIST]] tasks, one random permutation of the input pixels per task. The comparison follows the hyperparameter search of the earlier work on dropout for this benchmark as the source cites it: dropout with a probability of 0.2 on the input and 0.5 on the other hidden layers, with early stopping on the validation error over all permutations seen to date (Appendix 4.1 of the source). The network is a fully connected multilayer network with rectified linear units; Table 1 of the source gives the hidden-layer width as a range that was searched for the dropout comparison. The dashed line of Figure 2B of the source is the performance on a single task only, and the blue and red curves are the average performance across all tasks with dropout and with elastic weight consolidation.

## Remarks

- The result is empirical, and the source does not report the initialization, the loss or the sizes at which the experiment runs in the main text.
- The source does not say how many tasks the dropout comparison reaches before it stops scaling; the figure shows the average performance across tasks as the number of tasks grows.
- This is the comparison the source draws against earlier attempts that "have only achieved reasonable results on up to two random permutations" (Section 2.1 of the source), citing the work they name.
