---
type: result
summary: "On online permuted MNIST, L2 regularization and shrink-and-perturb reduce the loss of plasticity, Adam, dropout and online normalization worsen it, and none of them removes it."
rigor: empirical
provenance: published
source: "[[dohare2023maintaining]]"
locator: "Section 5, Figure 4"
assumes: ["[[Permuted MNIST]]", "[[Rectified linear activation]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
unreported: ["initialization"]
shows: ["[[Loss of plasticity]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

On [[Permuted MNIST|online permuted MNIST]], with the network of three hidden layers of 2000 [[Rectified linear activation|rectified]] units each trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[cross-entropy loss]] for 800 tasks, $L^2$ regularization and shrink-and-perturb reduce the fall of accuracy across tasks, while dropout, online normalization and Adam make it worse; none of the five methods, nor plain backpropagation, keeps the accuracy from falling.

```quote
None of the existing methods fully maintain plasticity. Some popular methods like normalization, Adam, and dropout worsen the loss of plasticity. On the other hand, $L^2$-regularization and shrink-and-perturb reduce the loss of plasticity. Shrink-and-perturb is particularly effective, as it almost entirely mitigates the loss of plasticity.
```

## Method

Each method is run with the hyperparameter setting that gives it the highest average accuracy over the 800 tasks, chosen from a sweep of three settings per method (Appendix A); the lines plotted are therefore representative of the best performance of each method and not its best possible performance. All methods use a step size of 0.003, the best-performing step size for plain backpropagation. For dropout the setting plotted has probability 0.1 rather than the one with the highest accuracy, which was 0.03 and performs almost as plain backpropagation. The networks are the same as in the experiment on the correlates of the loss, with the weights drawn from a Kaiming distribution that the source names and does not specify further, and accuracy is averaged over 30 runs except in the sweep, which uses 10.

## Remarks

- The paper reports that $L^2$ regularization and shrink-and-perturb are both sensitive to their hyperparameters, and that outside a narrow range of values they make the loss worse (Section 5).
- Shrink-and-perturb shrinks all the weights and adds a small amount of random noise to them at every update; the paper reports that both parts are needed, since $L^2$ regularization alone does not remove the loss (Section 5).
- The paper reports that dropout performs worse than plain backpropagation, and that its three correlates do not explain why (Section 5).
