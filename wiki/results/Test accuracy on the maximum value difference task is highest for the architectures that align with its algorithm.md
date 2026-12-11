---
type: result
summary: "On the maximum value difference task an MLP reaches 9% test accuracy against 96% for Deep Sets, and an MLP fed the treasures sorted by value reaches perfect accuracy, as the alignment of each model with the task's algorithm predicts."
rigor: empirical
provenance: published
source: "[[xu2019whatchan]]"
locator: "Section 4.1, Figure 3(a)"
about: ["[[Algorithmic alignment]]"]
architectures: ["[[Multilayer perceptron]]", "[[Graph neural networks]]"]
unreported: [initialization]
review: draft
---

Each object of the task is a treasure with a location, a value and a color, and the target is the difference in value between the most and the least valuable treasure. The [[Multilayer perceptron|MLP]] does not generalize and only has 9% test accuracy, while Deep Sets has 96%; GNNs also have high test accuracies. When the treasures are sorted by value before training, the task reduces to a simple subtraction of the two extreme values, and the sorted MLP achieves perfect test accuracy.

```quote
The test accuracy follows our prediction (Fig. 3(a)). MLP does not generalize and only has 9% test accuracy, while Deep Sets has 96%. Interestingly, if we sort the treasures by value (Sorted MLP in Fig. 3(a)), MLP achieves perfect test accuracy. This observation can be explained with our theory—when the treasures are sorted, the reasoning algorithm is reduced to a simple subtraction: [...] which has a low sample complexity for even MLPs (Theorem 3.5). GNNs also have high test accuracies.
```

## Method

The source trains each model to predict the difference in value between the most and the least valuable treasure of a universe of 25 treasures, each described by a location, a value and a color, over 50,000 training examples, and reports the test accuracy of each at the hyperparameter setting with the best validation accuracy (Section 4.1, Appendix G.1). All models are trained with Adam and cross-entropy and tuned until they perfectly fit their training sets, so that the test accuracy reflects generalization (Section 4, Appendix G). The numbers above are the ones the source prints in its Section 4.1 and Figure 3(a).

## Remarks

- The source reads the ordering of the results through [[Algorithmic alignment (definition)]]: Deep Sets computes a summary statistic as a sum of per-object features followed by pooling, so each of its MLPs learns a simple step, while a plain MLP must express the maximum and the minimum as one polynomial over all objects, which [[Better alignment of an MLP module with a polynomial target grows with its degree]] bounds as expensive; sorting the treasures reduces the algorithm to a subtraction, which even an MLP learns easily.
- The experiment compares test accuracies at one training-set size; it does not measure sample complexities, and the ordering of the accuracies is the evidence the source reads as the ordering of the alignment.
- The source does not report the initialization scheme of these runs; the training regime is reported — Adam with a learning-rate decay, cross-entropy loss, the epochs and batch sizes of the Method section — and the models are tuned until the training loss is fitted (Section 4, Appendix G).