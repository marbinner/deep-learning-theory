---
type: result
summary: "On the monster trainer task the test accuracy of a four-iteration GNN rises by 23% when the training set grows from 40,000 to 80,000 points, against 0.2% for Deep Sets."
rigor: empirical
provenance: published
source: "[[xu2019whatchan]]"
locator: "Section 4.3, Figure 4"
about: ["[[Algorithmic alignment]]"]
architectures: ["[[Graph neural networks]]"]
unreported: [initialization]
review: draft
---

The source trains the models of [[Test accuracy on the monster trainer task is highest for the GNNs that align with its dynamic program]] on sub-sampled training sets and evaluates them on the same test set, plotting test accuracy against the training-set size (Figure 4). The test accuracy of GNN4 — a [[Message-passing GNN|message-passing GNN]] with four iterations — increases by 23% when the number of training samples grows from 40,000 to 80,000, against 0.2% for Deep Sets: the source reads the faster rise as the better alignment of the GNN with the dynamic-programming solution needing fewer samples.

```quote
Figure 4: Test accuracy vs. training set size for models trained on sub-sampled training sets and evaluated on the same test set of monster trainer (DP task). Test accuracies increase faster when a neural network aligns well with an algorithmic solution of the task. For example, the test accuracy of GNN4 increases by $23\%$ when the number of training samples increases from $40,000$ to $80,000$, which is much higher than that of Deep Sets ($0.2\%$).
```

## Method

The source trains each model on training sets sub-sampled down from the 200,000 examples of the monster trainer task, and evaluates every model on the same test set, plotting test accuracy against the number of training samples (Section 4.3, Figure 4, Appendix G.3). The task's data are 200,000 training examples with rejection sampling so that the minimum-cost shortest path has length 3 to 7, 6,000 validation and 6,000 test examples (Appendix G.3). All models are trained with Adam and cross-entropy, with the learning rate decayed by 0.5 every 50 steps, for 300 epochs and a batch size of 128 or 64 (Appendix G.3), and are tuned until they perfectly fit their training sets (Section 4). The initialization scheme is not reported. The numbers above are the ones the source prints in its Figure 4 caption.

## Remarks

- The source reads the slower rise of the models that align worse as their needing more training samples to reach similar generalization performance (Section 4.3): "the test accuracy increases more slowly for models that align worse with the task, which implies they need more training samples to achieve similar generalization performance". The accuracy rise is not the sample complexity of [[Algorithmic alignment (definition)]]; the source observes the pattern the theory predicts, and leaves the sample complexity of end-to-end learning to future work (Section 3.2).
- The source does not report the initialization scheme of these runs; the training regime is reported — Adam with a learning-rate decay, cross-entropy loss, 300 epochs and a batch size of 128 or 64 (Appendix G.3) — and the models are tuned until the training loss is fitted (Section 4).