---
type: result
summary: Making the last layer of a tuned graph neural network fully adjacent relieves the over-squashing bottleneck and improves the state of the art on four long-range benchmarks without retuning.
rigor: empirical
provenance: published
source: "[[alon2021bottleneck]]"
locator: "Section 4.2"
assumes: ["[[Message-passing GNN]]", "[[Semi-supervised node classification on a graph]]"]
shows: ["[[Oversquashing (definition)]]"]
unreported: [initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On four benchmarks whose predictions depend on long-range interaction, making the last layer of a [[Message-passing GNN|message-passing]] GNN of [[Graph neural networks]] fully adjacent — every node attends to every other node in that one layer — relieves [[Oversquashing (definition)|over-squashing]] and improves extensively tuned models without any retuning or added weights: the average error rate falls by $42\%$ on QM9 across six GNN types, by $12\%$ on ENZYMES and by $4.8\%$ on NCI1, and on VarMisuse the model reaches a new state of the art. The source rules out two other explanations of the gain. It is not increased reachability: the QM9 graphs have average diameter $6.35 \pm 0.91$ and most models were trained with $K = 8$ layers, so at least $90\%$ of the examples had enough layers to reach every node already. It is not a larger hidden size: doubling the dimensions improves the error by only about $5.5\%$, against the $42\%$ of the fully-adjacent layer.

```quote
breaking the bottleneck using a simple fully adjacent layer reduces the error rate by 42% in the QM9 dataset, by 12% in ENZYMES, by 4.8% in NCI1, and improves accuracy in VarMisuse, without any additional tuning.
```

## Method

The source reports this in its Sections 4.2 to 4.4. It takes models tuned by previous work on QM9 (quantum-chemistry regression), ENZYMES and NCI1 (graph classification) and VarMisuse (program analysis), re-trains each with the authors' original code and no additional tuning, and compares the base model with the same model whose $K$-th layer is replaced by a fully-adjacent layer. The fully-adjacent layer changes only the adjacency of a single layer, not the layer type and not the number of weights, so the first $K - 1$ layers still use the sparse graph. To rule out reachability the source measures the graph diameters; to rule out hidden size it trains models with doubled dimensions. The improvements are averaged over the reported random seeds and target properties.

## Remarks

The fully-adjacent layer is a probe, not a proposed architecture: the source says its purpose is "merely to demonstrate that over-squashing in GNNs is so prevalent and untreated that even the simplest solution helps", and that its main contribution is highlighting the problem rather than the solution. The four benchmarks are real but heterogeneous, and the gain of a single intervention on models tuned by others measures how much over-squashing was leaving on the table, not how well a fully-adjacent last layer can be tuned to be. The diameter argument rules out reachability on QM9 only; on the other benchmarks the number of layers against the diameter is not reported.