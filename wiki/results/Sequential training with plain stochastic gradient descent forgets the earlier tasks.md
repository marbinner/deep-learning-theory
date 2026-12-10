---
type: result
summary: A fully connected network trained by plain stochastic gradient descent on permuted MNIST tasks in sequence loses its performance on the earlier tasks; a fixed quadratic constraint on every weight blocks the new task instead.
rigor: empirical
provenance: published
source: "[[kirkpatrick2017overcoming]]"
locator: "Section 2.1, Figure 2A"
assumes: ["[[Permuted MNIST]]", "[[Stochastic gradient descent (definition)]]"]
shows: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective, regime]
review: draft
---

[[kirkpatrick2017overcoming]] trained a fully connected multilayer network with rectified linear units on several supervised learning tasks in sequence, each task a [[permuted MNIST]] problem: the input pixels of all images shuffled by one fixed random permutation. Within each task the data were shuffled and processed in small batches — by plain stochastic gradient descent in the curves of Figure 2A of the source — and after a fixed amount of training on a task no further training was allowed on it. The report is of what happened to the performance on the tasks already seen:

- Training on the sequence with plain stochastic gradient descent incurs catastrophic forgetting: at the point at which training switches from the first task (A) to the second (B), the performance on task B climbs while the performance on task A falls steeply, and "the forgetting of task A compounds further with more training time, and the addition of subsequent tasks". The source's sentence renders the two directions of Figure 2A the other way round — "the performance for task B falls rapidly, while for task A it climbs steeply" — against what its own account of the setting says (training on task A has stopped when training on task B begins); this note states the observation as [[zenke2017continual]] reports it, and flags the inversion where it quotes.
- Regularizing the network with a fixed quadratic ($\ell_2$) constraint on every weight does not solve this: performance on task A then degrades much less severely, but task B cannot be learned properly, because the constraint protects all weights equally and leaves little spare capacity for learning on B.

```quote
Training on this sequence of tasks with plain stochastic gradient descent (SGD) incurs catastrophic forgetting, as demonstrated in Figure 2A. [...] At the point at which the training regime switches from training on the first task (A) to training on the second (B), the performance for task B falls rapidly, while for task A it climbs steeply. [...] This problem cannot be countered by regularizing the network with a fixed quadratic constraint for each weight (green curves, L2 regularization): here, the performance in task A degrades much less severely, but task B cannot be learned properly as the constraint protects all weights equally, leaving little spare capacity for learning on B.
```

## Method

The tasks are [[permuted MNIST]] tasks, one random permutation of the input pixels per task, following the scheme of the continual learning literature as the source cites it. The network is a fully connected multilayer network with rectified linear units; the MNIST experiments of the source use two hidden layers of 400 units (Appendix 4.1, Table 1 of the source). Training is by shuffling the data within each task and processing it in small batches, with no further training on a task once the regime has moved to the next. The curves of Figure 2A of the source are test performance on the testing sets of two tasks, A and B, as the training regime switches between them; the green curves add the fixed quadratic constraint and the red curves elastic weight consolidation.

## Remarks

- The result is empirical. The source does not report the initialization of the network, the loss it trains or the sizes at which the experiment runs in the main text; the appendix gives the hyperparameters: a learning rate of $10^{-3}$, two hidden layers of 400 units, and 20 epochs per dataset for the curve of Figure 2A (Appendix 4.1, Table 1 of the source, which the source labels for "the three graphs in Figure 3 of the main text" while the main text labels the same curves Figure 2A; the values match).
- The source states the phenomenon as occurring "specifically when the network is trained sequentially on multiple tasks because the weights in the network that are important for task A are changed to meet the objectives of task B" (Section 1 of the source); that is the source's account of the cause, not part of the observation.
- The same source reports that stochastic gradient descent with dropout regularization alone does not scale to many tasks (Section 2.1, Figure 2B), and that elastic weight consolidation learns many tasks in sequence with only modest growth in the error rates; those are separate findings, stated in their own notes.
