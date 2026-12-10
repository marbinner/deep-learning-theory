---
type: result
summary: On permuted MNIST, a network trained by stochastic gradient descent without synaptic consolidation learns the most recent task and rapidly forgets previous ones, while with consolidation it retains high accuracy on the first task.
rigor: empirical
provenance: published
source: "[[zenke2017continual]]"
locator: "Section 5.2, Figure 3"
assumes: ["[[Permuted MNIST]]", "[[Adam]]", "[[Cross-entropy loss]]"]
about: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, regime]
review: draft
---

[[zenke2017continual]] trained a multi-layer perceptron with two hidden layers of 2000 rectified units each and a softmax loss on the permuted MNIST benchmark: ten tasks, each a different random permutation of all MNIST pixels. To establish a baseline, the network was first trained without synaptic consolidation on all tasks sequentially: the system exhibits catastrophic forgetting, it learns to solve the most recent task but rapidly forgets about previous tasks. When synaptic consolidation was enabled with a sensible choice of its strength, the same network retained high classification accuracy on the first task while being trained on nine additional tasks, learned to solve all other tasks with high accuracy, and performed only slightly worse than a network which had trained on all data simultaneously. These results were consistent across training and validation error and comparable to the results reported with elastic weight consolidation.

```quote
In this scenario the system exhibits catastrophic forgetting, i.e. it learns to solve the most recent task, but rapidly forgets about previous tasks (blue line, Fig. 3). In contrast to that, when enabling synaptic consolidation, with a sensible choice for $c>0$, the same network retains high classification accuracy on Task 1 while being trained on 9 additional tasks (Fig. 3).
```

## Method

The permuted MNIST benchmark randomly permutes all MNIST pixels differently for each task; the source uses ten tasks (Section 5.2 of the source). The network is a multi-layer perceptron with two hidden layers of 2000 rectified units each and a softmax loss, trained with Adam at the same parameters as the split MNIST benchmark, a mini-batch size of 256, twenty epochs per task, and the state of the Adam optimizer maintained between tasks; the consolidation strength $c=0.1$ was determined by a coarse grid search on a held-out validation set. The final test error was computed on data from the MNIST test set. The blue, green and red lines of Figure 3 of the source are the training and test error of the network without consolidation and the training error with it, against the number of tasks; the gray points are data for elastic weight consolidation extracted and replotted from the source it cites.

## Remarks

- The result is empirical, and the source does not report the initialization of the network or the sizes at which the experiment runs beyond the layer widths and epochs given above. The loss is reported: a softmax loss (Section 5.2 of the source), so `objective` is a condition the note names through its Method rather than an unreported part.
- The state of the Adam optimizer is maintained between tasks in this benchmark, unlike in the split MNIST benchmark of the same source where it is reset after each task.
- The consolidation strength is a hyperparameter tuned on a held-out validation set; the source does not report how sensitive the result is to it on this benchmark.
- The source compares its consolidation against elastic weight consolidation by replotted data, and says the results are comparable; it does not run elastic weight consolidation itself on this benchmark.

> [!notation]
> - $c$ — the strength of the synaptic consolidation penalty: it multiplies the penalty term in Equation 4 of the source, and $c=0$ turns consolidation off.
