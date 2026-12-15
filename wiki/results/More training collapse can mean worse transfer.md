---
type: result
summary: Across checkpoints of a pre-trained network, the ones with stronger training collapse transfer worse to a finer downstream task.
rigor: empirical
provenance: published
source: "[[hui2022limitations]]"
locator: "Section 4 and Figure 5"
uses: ["[[The four properties of neural collapse]]"]
review: draft
---

Pre-train a network on a binary super-class task and then fine-tune it on a finer task drawn from the same inputs. Across checkpoints saved during pre-training, the checkpoints with a smaller within-class to between-class variance ratio on the pre-training set — that is, more training collapse — are correlated with lower test accuracy after fine-tuning.

```quote
We find that stronger train collapse (i.e. lower variance) is correlated with lower downstream test accuracy. [...] As illustrated in Figure 5, we see that for both MNIST and CIFAR-10, the checkpoints with more Train Collapse gives worse transfer-performance on downstream tasks. That is, in these settings more Train Collapse actually leads to learning worse features. This demonstrates that neural collapse does not always lead to good representation learning— and in some settings, collapse actually harms representation quality.
```

## Method

Two settings are used. On MNIST, a fully connected network with three hidden layers of 1024 units is pre-trained on a binary split of the digits (odd against even) with 1000 training examples, then fine-tuned on the ten-class task with 500 examples. On CIFAR10, ResNet18 is pre-trained on a binary split of eight of the ten classes into four objects and four animals, with 20,000 training examples, then fine-tuned on the eight-class task with 10,000 examples. Pre-training and fine-tuning use SGD with momentum $0.9$ and cross-entropy for 100,000 iterations, with cosine annealing; the learning rate for fine-tuning is chosen from a sweep. The reported quantity is the pre-training train variance of each checkpoint against downstream test accuracy after fine-tuning.

## Remarks

The relation is measured across checkpoints saved during pre-training, so it is a correlation, not a causal statement about collapse. The authors present it as evidence that training collapse is not always desirable for representation learning, and they give a separate argument that a model whose features even weakly test-collapse on the test distribution cannot be classified on the finer task by any classifier reading its collapsed features.
