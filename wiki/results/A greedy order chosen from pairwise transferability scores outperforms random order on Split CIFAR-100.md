---
type: result
summary: On Split CIFAR-100 with DER++, a greedy task order that uses pairwise base transferability scores between simple ResNet18 models attains higher average accuracy than random ordering.
rigor: empirical
provenance: published
source: "[[nguyen2025sequence]]"
locator: "Section 5.2, Figure 2; Algorithm 1, Section 4.1"
about: ["[[Dependence on task order]]"]
assumes: ["[[CIFAR-100]]", "[[Stochastic gradient descent (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization]
review: draft
---

On Split [[CIFAR-100]], the HCTOS heuristic — which trains a simple model on a subset of each task, computes pairwise base transferability scores between tasks, and greedily picks at each step the task with the smallest total transferability score to the remaining tasks — selects task orders with higher average accuracy than random ordering for DER++ with buffer size 360. The effect is reported for one batch of 20 tasks and for four batches of 5 tasks, with ResNet18 simple models trained on 20 random samples per class and LogME as the base transferability metric, and the source reports that the improvement persists across sample sizes and base transferability metrics. The source states that the continual-learning runs use [[Stochastic gradient descent (definition)|SGD]] with learning rate 0.03 and 50 epochs per task in its experiment setup (Section 5.1.3).

```quote
We consider the Split CIFAR-100 benchmark and conduct our experiments using DER++ with a buffer size of 360. For the simple models in Algorithm 1, we use ResNet18 as the model architecture and restrict to only 20 random samples per class for training. We also use LogME as the base transferability metric. [...] Figure 2 shows the results for these experiments, where we observe that our algorithm can select better task sequences than the random baseline in both single-batch and multiple-batch settings.
```

## Method

Empirical. Algorithm 1 of the source trains a simple model on a subset of each task, computes the pairwise transferability score from that model to every other task's data, and builds the order greedily by selecting the remaining task whose total score to the other remaining tasks is smallest. The continual-learning algorithm is DER++ with buffer size 360, on Split CIFAR-100 (ten disjoint tasks of ten classes each, Section 5.1.1); the simple models are ResNet18 trained on 20 random samples per class and the base metric is LogME (Section 5.2). The source reports average accuracy over the task sequences, with errors over runs, and repeats the experiment with one batch of 20 tasks and four batches of 5 tasks (Section 5.2).

## Remarks

- The result compares HCTOS with random ordering, not with the optimal order or with an exact search over the 20! permutations.
- Pairwise transferability scores are computed from simple models on a subset of data, not from the continual-learning model as it moves through the sequence.
- The source says that computing its sequence-transferability measures exactly requires running the continual-learning algorithm (Section 3.3); HCTOS uses only the pairwise base scores as a proxy.
