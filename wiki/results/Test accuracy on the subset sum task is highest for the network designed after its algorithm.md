---
type: result
summary: "On the NP-hard subset sum task the GNNs fail to generalize while Neural Exhaustive Search, designed after the exhaustive-search algorithm, reaches 98% test accuracy; guessing reaches 50%."
rigor: empirical
provenance: published
source: "[[xu2019whatchan]]"
locator: "Section 4.4, Figure 3(d)"
about: ["[[Algorithmic alignment]]"]
architectures: ["[[Graph neural networks]]", "[[Multilayer perceptron]]"]
unreported: [initialization]
review: draft
---

The subset sum task asks, given a set of numbers, whether some subset sums to zero; it is NP-hard and has no dynamic-programming solution, so the source's framework predicts that [[Message-passing GNN|GNNs]] cannot learn it sample-efficiently. The source designs Neural Exhaustive Search (NES) after the exhaustive-search algorithm — it enumerates all subsets, passes each through an LSTM and an MLP that only have to check whether the subset sums to zero, and aggregates with max-pooling over the $2^{6}-1$ non-empty subsets of its universe. NES has 98% test accuracy, while the other models perform much worse; the source reports that a model that guesses reaches 50% (Section 4.4, Figure 3; the guessing baseline is in the caption of Figure 3(d)).

```quote
Therefore, our framework predicts that GNN cannot generalize on this task. One subset sum algorithm is exhaustive search, where we enumerate all $2^{|S|}$ possible subsets $\tau$ and check whether $\tau$ has zero-sum. Following this algorithm, we design a similarly structured neural network which we call Neural Exhaustive Search (NES). [...] Indeed, NES has 98% test accuracy, while other models perform much worse (Fig. 3(d)).
```

## Method

The source trains NES and the other architectures on the subset sum task over sets of 6 numbers, enumerating all $2^{6}-1$ non-empty subsets, over 40,000 training examples with balanced yes and no answers, and reports the test accuracy of each (Section 4.4, Appendix G.4). All models are tuned until they perfectly fit their training sets (Section 4, Appendix G). The numbers above are the ones the source prints in its Section 4.4, Figure 3(d) and Appendix G.4.

## Remarks

- The task is the limit of the framework in the other direction: the alignment is designed into the network from the known structure of the exhaustive-search algorithm, which the source names, together with the search over algorithmic structures, as a direction for future work (Sections 4.4 and 5).
- The prediction that GNNs fail on subset sum rests on dynamic programs not covering NP-hard problems; the failure of the GNNs in Figure 3(d) is the experiment the source reads as confirming it.
- The source does not report the initialization scheme of these runs; the training regime is reported — Adam with a learning-rate decay, cross-entropy loss, 300 epochs and a batch size of 64 — and the models are tuned until the training loss is fitted (Section 4, Appendix G.4).