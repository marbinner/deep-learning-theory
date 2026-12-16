---
type: result
summary: Distributed alignment search finds a distributed alignment with interchange intervention accuracy one between a three-layer ReLU network and the tree-structured algorithm for hierarchical equality.
rigor: empirical
provenance: published
source: "[[geiger2024finding]]"
locator: "Section 4, with Table 1 and Appendix A.2"
assumes: ["[[Hierarchical equality task]]", "[[Balanced class sizes]]", "[[Cross-entropy loss]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization]
shows: ["[[Constructive abstraction]]"]
quantity: ["[[Interchange intervention accuracy]]"]
review: draft
---

A three-layer feed-forward network with ReLU activations, trained on the [[hierarchical equality task]], is aligned by [[distributed alignment search]] with the tree-structured algorithm that computes the equality of the first pair and of the second pair and compares the two. With a hidden layer of 16 units and an intervention size of eight, the learned distributed alignment reaches an interchange intervention accuracy of one on the training data; the best alignment found by brute-force search over localist alignments reaches 0.60, and the best localist alignment built from the learned rotation reaches 0.73.

```quote
The best alignments found are with the ‘Both Equality Relations’ model that is widely assumed in the cognitive science literature. For all causal models, DAS learns a more faithful alignment (higher IIA) than a brute-force search through localist alignments. This result is most pronounced for ‘Both Equality Relations’, where DAS learns perfect or near-perfect alignments under a number of settings, whereas the best brute-force alignment achieves only 0.60 and the best localist alignment achieves only 0.73.
```

## Method

The network has three layers with ReLU activations, a softmax output, and each input object is represented by a randomly initialized vector of dimension $d$. It is trained on 1.92 million input–output pairs for ten epochs, reaching 100% accuracy on the training set and on a held-out set of unseen pairs. All datasets were balanced across the two labels during standard and interchange intervention training. For each high-level model, 640 thousand base–source–intervention pairs are generated and 19.2 thousand are held out, with batch size 6.4 thousand, learning rate $10^{-3}$, and early stopping with a patience of 10 thousand steps. The rotation is learned with a differentiable training objective (Definition 4); in the experiments the loss is the cross entropy between the high-level output distribution and the push-forward under the translation of the low-level output distribution. It starts from PyTorch's default initialization of the orthogonal matrix, which the paper says matters for finding a good local optimum (Appendix D), and the reported numbers are the best of three runs with distinct seeds.

## Remarks

- The table in the paper reports the interchange intervention accuracy of the learned alignment on the training data, and the paper says the models solve the task perfectly; the result is about the alignment of a network that already computes the task, not about how the network learned it.
- The paper also aligns the same high-level model with two alternatives, one that represents only the equality of the first pair and one that represents the identity of the first object; the both-relations model gives the highest accuracy.
- The paper checks the method on a randomly initialized network that is at chance on the task. There the accuracy is 0.50 for hidden layers of 16 and 64 units and rises to 0.64 for a hidden layer of 4096 units (Section 4.4). The paper reads this as a check that DAS cannot construct entirely new behaviour from random structure, and the accuracy rises with the size of the representation.
- The paper does not report the weight initialization of the network, so this note records it as unreported. It names no optimizer for training the network, while the rotation is optimized with stochastic gradient descent (Section 3.5), so no condition on the algorithm is recorded for the network's training.
