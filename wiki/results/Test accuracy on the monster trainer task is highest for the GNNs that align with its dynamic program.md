---
type: result
summary: "On the monster trainer shortest-path task only GNNs with at least four iterations generalize, with 94% test accuracy at four iterations against 95% at seven, while Bellman-Ford needs seven."
rigor: empirical
provenance: published
source: "[[xu2019whatchan]]"
locator: "Section 4.3, Figure 3(c)"
about: ["[[Algorithmic alignment]]"]
architectures: ["[[Graph neural networks]]"]
unreported: [initialization]
review: draft
---

The monster trainer task is a shortest-path game with unknown cost functions that the models must learn; the paper reads its solution as a dynamic program whose update a [[Message-passing GNN|message-passing GNN]] step imitates, the GNN aligning with an optimized Bellman-Ford that runs Bellman-Ford forwards and backwards and needs half the iterations (Section 4.3, Appendix G.3). In Figure 3(c) of the source, only GNNs with at least four iterations generalize well, and GNNs with four iterations have almost identical test accuracy as GNNs with seven iterations (94% vs 95%), although Bellman-Ford needs seven iterations.

```quote
In Fig. 3(c), only GNNs with at least four iterations generalize well. The empirical result confirms our theory: a neural network can sample efficiently learn a task if it aligns with a correct algorithm. Interestingly, GNN does not need as many iterations as Bellman-Ford. While Bellman-Ford needs $N=7$ iterations, GNNs with four iterations have almost identical test accuracy as GNNs with seven iterations (94% vs 95%). This can also be explained through algorithmic alignment, as GNN aligns with an optimized version of Bellman-Ford, which we explain in Appendix G.3.
```

## Method

The source trains models on the monster trainer game, a shortest-path variant with unknown cost functions on a world of a trainer and 10 monsters, over 200,000 training examples, and reports the test accuracy of GNNs with different numbers of iterations against the other architectures (Section 4.3, Appendix G.3). All models are trained with Adam and cross-entropy and tuned until they perfectly fit their training sets (Section 4, Appendix G). The numbers above are the ones the source prints in its Section 4.3 and Figure 3(c).

## Remarks

- The source reads the result through [[Algorithmic alignment (definition)]]: the aggregation step of a GNN stands for the dynamic-programming update, so a GNN with enough iterations simulates the Bellman-Ford recursion, and [[Better algorithmic alignment improves the sample complexity]] predicts that it learns the task from few samples when the update is simple.
- The source also formulates visual question answering and intuitive physics as dynamic programs and reads its framework as explaining why GNNs are effective on them (Section 4.3); those are readings, not experiments of this paper.
- The source does not report the initialization scheme of these runs; the training regime is reported — Adam with a learning-rate decay, cross-entropy loss, 300 epochs and a batch size of 128 or 64 — and the models are tuned until the training loss is fitted (Section 4, Appendix G.3).