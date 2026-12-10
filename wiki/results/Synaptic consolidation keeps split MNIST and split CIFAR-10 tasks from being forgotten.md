---
type: result
summary: On split MNIST and split CIFAR-10, a network trained by stochastic gradient descent without consolidation falls back to chance level on its earliest tasks after all five, while synaptic consolidation keeps the degradation minor.
rigor: empirical
provenance: published
source: "[[zenke2017continual]]"
locator: "Section 5.1, Figure 2; Section 5.3, Figure 4"
assumes: ["[[Split MNIST]]", "[[CIFAR-10]]", "[[Adam]]", "[[Stochastic gradient descent (definition)]]", "[[Cross-entropy loss]]"]
about: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [initialization, regime]
review: draft
---

[[zenke2017continual]] trained a small multi-layer perceptron with two hidden layers of 256 units each and a multi-head readout on a split MNIST benchmark: the full MNIST training set split into five subsets of consecutive digits, each task distinguishing two consecutive digits, trained in sequence with the adaptive optimizer Adam and the optimizer state reset after each task. Without synaptic consolidation, the networks show substantial loss in accuracy on the first task as soon as the second is trained, and when the network has seen all MNIST digits the average accuracy on the first two tasks, corresponding to the first four digits, has dropped back to chance level. With consolidation the degradation on these tasks is minor. On split CIFAR-10, a convolutional network trained on the first five categories and then on the remaining five, the network with consolidation performed significantly better on both tasks than the control without consolidation, with a small but significant difference of about 4.5% in validation accuracy on the second task that the authors read as improved transfer learning.

```quote
Similarly, when the network has seen all MNIST digits, on average, the accuracy on the first two tasks, corresponding to the first four digits, has dropped back to chance levels in the cases without consolidation whereas the model with consolidation only shows minor degradation in performance on these tasks (Fig. 2).
```

## Method

The split MNIST benchmark splits the full MNIST training data set into five subsets of consecutive digits, the five tasks distinguishing two consecutive digits from 0 to 10 (Section 5.1 of the source). The network is a multi-layer perceptron with two hidden layers of 256 units each with rectified linear nonlinearities, a categorical cross-entropy loss computed only for the digits present in the current task, minibatch size 64, ten epochs per task, and Adam at a learning rate of $1 \times 10^{-3}$ with the optimizer state reset after each task. The split CIFAR-10 benchmark uses the default CIFAR-10 convolutional network architecture of Keras, with the CIFAR-10 dataset split into two tasks of five classes each, and a multi-head readout, 60 epochs per task, Adam at the same learning rate, and ten repetitions (Sections 5.3 and Appendix A of the source). The consolidation penalty is the one of Equation 4 of the source, with the importance of Equation 5 and a damping parameter that keeps its denominator away from zero.

## Remarks

- The result is empirical, and the source does not report the initialization of the network or the sizes at which the experiments run beyond the layer widths and epochs given above. The loss is reported — a standard categorical cross-entropy loss function (Section 5.1 of the source) — so `objective` is a condition the note names through its Method rather than an unreported part.
- The data and the target of each benchmark are named by the conditions the note assumes: [[Split MNIST]] for the first, [[CIFAR-10]] for the second, split into two tasks of five classes each in both.
- The multi-head readout computes the loss only for the digits present in the current task, which the source says avoids the complication of crosstalk between digits at the readout layer; a single head over all digits is a different, harder setting.
- The source compares consolidation on ($c=1$) against consolidation off ($c=0$) on split MNIST, and consolidation at $c=0.1$ against $c=0$ on split CIFAR-10; the strength $c$ is a hyperparameter.
- The permuted MNIST benchmark of the same source is a separate finding, stated in its own note.

> [!notation]
> - $c$ — the strength of the synaptic consolidation penalty: it multiplies the penalty term in Equation 4 of the source, and $c=0$ turns consolidation off.
