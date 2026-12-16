---
type: result
summary: "On Pythia-70M and Gemma-2-2B, sparse feature circuits for four subject-verb agreement variants keep a high faithfulness on contrastive pairs not used to find them."
rigor: empirical
provenance: published
source: "[[marks2024sparse]]"
locator: "Section 3.2, Faithfulness and Completeness; Figure 3"
assumes: ["[[Feature circuits on subject-verb agreement]]", "[[Sparse autoencoder]]"]
uses: ["[[Faithfulness of a circuit]]"]
unreported: [initialization, objective]
models: []
architectures: ["[[Transformers]]"]
quantity: ["[[Faithfulness of a circuit]]"]
about: ["[[Circuits and mechanistic interpretability]]"]
review: draft
---

On Pythia-70M and Gemma-2-2B, the sparse feature circuits that [[marks2024sparse]] discover for the four variants of [[Feature circuits on subject-verb agreement|subject-verb agreement]] keep a high faithfulness on a test split of contrastive pairs that was not used to discover the circuits: the paper measures faithfulness and completeness on held-out data, and finds that the majority of the performance in Pythia-70M, respectively Gemma-2-2B, is explained by only 100, respectively 500 nodes, while around 1500, respectively 50000 neurons are required to explain half of the model's performance relative to its mean-ablated baseline — a faithfulness of 0.5 on the paper's scale — and the small circuits the paper annotates reach faithfulness 0.21 on both models. The evaluation drops the first third of the circuit, because the train and test splits do not contain identical tokens, which makes the early segments of the circuit hard to evaluate; the faithfulness score is the share of the gap between the whole model and the empty, mean-ablated circuit that the circuit fills, as defined in the Method section of this note.

```quote
When evaluating feature circuits for faithfuless and completeness, we use a test split of our dataset, consisting of contrastive pairs not used to discover the circuit. [...] We find that small feature circuits explain a large proportion of model behavior: the majority of performance in Pythia-70M, resp. Gemma-2-2B is explained by only $100$, resp. $500$ nodes. In contrast, around $1500$, resp. $50000$ neurons are required to explain half the performance.
```

> [!notation]
> - $C$ — a circuit: a set of nodes of the model's computation graph.
> - $M$ — the whole model, the circuit with every node in it.
> - $r$ — the task metric of the paper, averaged over the inputs of the evaluation set; the source writes it `m`.

## Method

The pairs are contrastive pairs of inputs that differ only in the grammatical number of the subject, adapted from the data of Finlayson et al. (2021); the model's task is to choose the appropriate verb inflection. Each node of a feature circuit is a sparse-autoencoder feature of the model's residual stream or one of its reconstruction error terms, and each node's indirect effect on the metric is computed by a linear approximation — attribution patching, or, for the nodes in the layer-0 MLP and the early residual-stream layers where it underestimates the true effect, integrated gradients — averaged over the inputs of the train split. The faithfulness of a circuit is measured on the held-out pairs by mean-ablating every node outside the circuit — features are set to their mean position-specific values — and taking the share of the gap between the whole model and the empty circuit that the circuit retains. Because the train and test splits share no tokens, the first third of the circuit is left out of the evaluation.

## Remarks

- The held-out pairs are pairs of the same task with the same generator as the train pairs; the paper does not test a different template family, a different task or a different model. The word "held-out" here names a test split of one dataset, not a new family of templates.
- The faithfulness number is a score on the metric of the task, normalized by the model's mean-ablated baseline: it says what share of the performance gap the circuit explains on the held-out pairs, not that the circuit's features are the ones the model uses on any other input.
- Removing the residual-stream error nodes severely disrupts the model and curtails the maximum faithfulness the circuits reach, so the held-out faithfulness is bounded by how well the autoencoder reconstructs the residual stream on those pairs.