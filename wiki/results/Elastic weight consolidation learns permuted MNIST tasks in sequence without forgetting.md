---
type: result
summary: On permuted MNIST, elastic weight consolidation lets a fully connected network learn a new task without forgetting the old ones, where plain stochastic gradient descent forgets and a uniform constraint blocks learning.
rigor: empirical
provenance: published
source: "[[kirkpatrick2017overcoming]]"
locator: "Section 2.1, Figure 2A"
assumes: ["[[Permuted MNIST]]", "[[Stochastic gradient descent (definition)]]"]
about: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective, regime]
review: draft
---

[[kirkpatrick2017overcoming]] trained a fully connected multilayer network with rectified linear units on [[permuted MNIST]] tasks in sequence, each task a fixed random permutation of the input pixels, training within each task by shuffling the data and processing it in small batches — by plain stochastic gradient descent in the curves of Figure 2A of the source. Training on the sequence with plain stochastic gradient descent incurs catastrophic forgetting: the performance on the first task falls steeply as the second is learned, and the forgetting compounds with more training time and more tasks — the source's own rendering of Figure 2A inverts the two directions, saying that "the performance for task B falls rapidly, while for task A it climbs steeply", which this note does not restate; a fixed quadratic ($\ell_2$) constraint on every weight protects the first task but leaves little spare capacity for the second. With elastic weight consolidation, which takes into account how important each weight is to the first task, the network can learn the second task well without forgetting the first, and it allows a large number of tasks to be learned in sequence with only modest growth in the error rates.

```quote
However, when we use EWC, and thus take into account how important each weight is to task A, the network can learn task B well without forgetting task A (red curves). [...] In contrast, EWC allows a large number of tasks to be learned in sequence, with only modest growth in the error rates.
```

## Method

The tasks are [[permuted MNIST]] tasks, one random permutation of the input pixels per task, following the scheme of the continual learning literature as the source cites it. The network is a fully connected multilayer network with rectified linear units; the MNIST experiments of the source use two hidden layers of 400 units and a learning rate of $10^{-3}$ (Appendix 4.1, Table 1 of the source). Elastic weight consolidation minimizes the loss of the new task plus a penalty on each parameter that is proportional to its Fisher information for the old task times the squared distance from its value at the end of the old task, with a strength $\lambda$ that sets how important the old task is compared to the new one (Equation 3 of the source). The red curves of Figure 2A of the source are the test performance on the two tasks as the training regime switches between them.

## Remarks

- The result is empirical, and the source does not report the initialization, the loss or the sizes at which the experiment runs in the main text; the appendix gives the hyperparameters of the curves of Figure 2 of the source.
- The penalty of elastic weight consolidation is the subject of the source's Equation 3; this note reports what the source observed with it, not a claim that it is optimal in any sense.
- The source attributes the success to taking into account how important each weight is to the old task, and compares it with neurobiological models of synaptic consolidation (Section 3 of the source); that is the source's account, not part of the observation.
