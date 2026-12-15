---
type: result
summary: On Fashion-MNIST, CIFAR-10 and CIFAR-100, zero-shot transfer task similarity yields a periphery-to-core order that beats core-to-periphery and a max-path order that beats min-path, both against random orders.
rigor: empirical
provenance: published
source: "[[li2025optimal]]"
locator: "Section 5.1, Eq. (16); Section 5.2, Figures 5 and 9"
about: ["[[Dependence on task order]]"]
assumes: ["[[Fashion-MNIST]]", "[[CIFAR-10]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Adam]]", "[[LeCun normal weight initialization]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

On [[Fashion-MNIST]], [[CIFAR-10]] and [[CIFAR-100]], with five binary image classification tasks drawn from the labels, [[Zero-shot transfer task similarity|zero-shot transfer task similarity]] estimated between separately trained networks orders the tasks: in all three settings, the periphery-to-core order outperforms the core-to-periphery order and the average over random orders, and the max-path order outperforms both the min-path order and random orders. The networks were trained with [[Cross-entropy loss|cross-entropy loss]] by [[Adam]], a [[Multilayer perceptron|multilayer perceptron]] for Fashion-MNIST and a [[Convolutional networks|convolutional network]] for CIFAR-10 and CIFAR-100 whose convolutional and dense layers the source says were initialized with [[LeCun normal weight initialization|LeCun normal initializers]]; the source does not state the initialization of the multilayer perceptron.

```quote
We estimated the performance of the periphery-to-core rule and max-path rule in task-incremental continual learning using Fashion-MNIST (Xiao et al., 2017), CIFAR-10, and CIFAR-100 dataset (Krizhevsky et al., 2009) (see Appendix C for the details). [...] In all three settings, we found that the periphery-to-core rule robustly outperforms the core-to-periphery rule and average performance over random ordering (Fig. 5a,c,e). Similarly, the max-path rule outperformed both the min-path rule and the random ordering (Fig. 5b,d,e; see also Bell & Lawrence (2022)).
```

## Method

Empirical. The source generates 100 task sets for Fashion-MNIST and CIFAR-10 by dividing ten labels into five pairs without replacement, and for CIFAR-100 by sampling ten labels and partitioning them into five binary tasks (Appendix C.3). The multilayer perceptron has two hidden layers of 128 and 64 ReLU units; the convolutional network has two convolutional layers, a dense layer of 256 ReLU units and a softmax output. Both are trained for five epochs per task with batch size 4 and learning rate $10^{-3}$ by Adam on the cross-entropy loss (Appendix C.3). Task similarity is the bidirectional zero-shot transfer similarity of [[Zero-shot transfer task similarity]], obtained from networks trained five epochs on each task and tested on each other task (Appendix C.4). Performance is the average test accuracy over all tasks after training, binned by the average estimated similarity; the random-order curve averages 30 random task orders per task set, and the max-path performance averages the two task orders that achieve the longest path (Appendix C.3). Reducing the data used to estimate similarity to 1% of the training data leaves the relative advantage of both rules over random order; at 0.1% the gain is not significant (Section 5.2, Figures 9 and 10).

## Remarks

- The experiment tests the periphery-to-core rule against the core-to-periphery order and the max-path rule against the min-path order, both against random order, not a search over all task orders or the best order of the true generative correlation matrix.
- The task similarity is an estimate from zero-shot transfer of finite-trained networks, not the correlation matrix of the linear model.
