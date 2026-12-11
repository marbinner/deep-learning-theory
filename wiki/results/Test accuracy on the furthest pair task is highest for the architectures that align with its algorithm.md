---
type: result
summary: "On the furthest pair task, where the target compares distances of every pair of objects, Deep Sets reaches only 21% test accuracy while GNNs reach more than 90%, as the alignment of one iteration of a GNN with pairwise comparison predicts."
rigor: empirical
provenance: published
source: "[[xu2019whatchan]]"
locator: "Section 4.2, Figure 3(b)"
about: ["[[Algorithmic alignment]]"]
architectures: ["[[Graph neural networks]]"]
unreported: [initialization]
review: draft
---

Each object of the task is a treasure as in [[Test accuracy on the maximum value difference task is highest for the architectures that align with its algorithm]], and the target is the colors of the two treasures at the largest distance. Deep Sets has only 21% test accuracy, while GNNs have more than 90% accuracy. The source's reading: one iteration of a GNN sums over all pairs of objects and compares pairwise information without learning a for-loop, while a Deep Set would have to encode a pairwise relation as a sum of individual objects, which its Claim 4.1 shows is impossible for a relation that vanishes exactly on equal pairs.

```quote
Our experiment confirms that GNNs generalize better than Deep Sets when learning relational argmax. [...] As predicted by our framework, Deep Sets has only 21% test accuracy, while GNNs have more than 90% accuracy.
```

## Method

The source trains each model to output the colors of the two treasures whose locations are farthest apart, on the same object setting as the maximum value difference task — 25 treasures per universe over 60,000 training examples — and reports the test accuracy of each (Section 4.2, Appendix G.2). All models are trained with Adam and cross-entropy and tuned until they perfectly fit their training sets (Section 4, Appendix G). The numbers above are the ones the source prints in its Section 4.2 and Figure 3(b).

## Remarks

- The target is a pairwise relation: the source's Claim 4.1 says no function of one object sums to a relation that is zero exactly when its two arguments are equal, so one MLP module of a Deep Set must learn the comparison over all pairs as one polynomial, which [[Better alignment of an MLP module with a polynomial target grows with its degree]] bounds as expensive.
- The corollary [[An MLP's sample complexity bound for a pairwise quadratic target is quadratic in the number of objects larger than a GNN's]] is the theoretical counterpart the source draws for a pairwise quadratic target.
- The source does not report the initialization scheme of these runs; the training regime is reported — Adam with a learning-rate decay, cross-entropy loss, the epochs and batch sizes of the Method section — and the models are tuned until the training loss is fitted (Section 4, Appendix G).