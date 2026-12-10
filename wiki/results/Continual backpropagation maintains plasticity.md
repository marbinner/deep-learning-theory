---
type: result
summary: "Continual backpropagation keeps accuracy from falling across 800 permuted MNIST tasks and 5000 ImageNet tasks, and the error from rising on slowly changing regression."
rigor: empirical
provenance: published
source: "[[dohare2023maintaining]]"
locator: "Section 6, Figures 6 and 7; Appendix B, Figure 10"
assumes: ["[[Permuted MNIST]]", "[[ImageNet]]", "[[Binary classification task]]", "[[Slowly changing regression]]", "[[Rectified linear activation]]", "[[Cross-entropy loss]]", "[[Squared loss]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[Continual backpropagation]]"]
unreported: ["initialization"]
excludes: ["[[Loss of plasticity]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

[[Continual backpropagation]] keeps the accuracy from falling across tasks on [[Permuted MNIST|online permuted MNIST]] over 800 tasks and on a sequence of 5000 [[binary classification task]]s built from [[ImageNet]], and keeps the error from rising on [[slowly changing regression]] for all six activations and for both [[Stochastic gradient descent (definition)|stochastic gradient descent]] and [[Adam]]. On the permuted MNIST sequence every other method the paper tries — plain backpropagation, $L^2$ regularization, shrink-and-perturb, dropout, online normalization and Adam — falls in accuracy; on the ImageNet sequence its accuracy on the 5000th task is higher than on the first, and it outperforms $L^2$ regularization and shrink-and-perturb.

```quote
Among all the algorithms, only continual backpropagation has a non-degrading performance. The performance of all the other algorithms degrades over time. [...] Continual backpropagation fully mitigates the loss of plasticity in Continual ImageNet. Its classification accuracy on the 5000th task is better than on the first task.
```

## Method

The permuted MNIST network is the network of three hidden layers of 2000 rectified units each trained by stochastic gradient descent at a step size of 0.003, and the accuracy is averaged over 30 runs for each replacement rate. The ImageNet network is the convolutional network of the earlier experiment, trained by stochastic gradient descent with momentum $0.9$, and each method is run for 5000 tasks with the hyperparameters that give it its best average accuracy over the 5000, chosen by a grid search, and averaged over 30 runs. On slowly changing regression the same experiment is reported to keep the error from rising for all six activations, with both stochastic gradient descent and Adam (Appendix B, Figure 10).

## Remarks

- The result excludes the loss of plasticity for the three supervised setups it reports — permuted MNIST, Continual ImageNet and slowly changing regression — and its reinforcement learning experiment is called preliminary (Appendix C).
- The two methods that come closest to it, $L^2$ regularization and shrink-and-perturb, reduce the fall without removing it, and the paper reports that both are sensitive to their hyperparameters (Section 5).
