---
type: result
summary: "In LLaMA-30b, binding difference vectors computed on one binding task restore accuracy on the capitals task after its binding is erased, while zero and random vectors give chance accuracy."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Section 5, Transfer across tasks, Table 2"
about: ["[[Entity binding]]"]
assumes: ["[[Binding task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On LLaMA-30b, [[feng2024binding]] take a three-pair ($n=3$) binding context from one binding task, erase its binding information by subtracting the target task's difference vector, and add back the difference vector computed on a source task. When the source is capitals, parallel, shapes or fruits, mean median-calibrated accuracy on the capitals target is 0.88, 0.87, 0.71 and 0.80 against chance 0.33, while the zeros and random-vector baselines reach 0.30 and 0.31; the bios source reaches 0.47. The source reads the transfer as evidence that binding vectors are task-agnostic.

```quote
Table 2 shows results for a variety of source tasks when using capitals as the target task. Accuracy is consistently high, even when the target task has limited surface similarity to the target task. For example, the shapes task asks questions about colored shapes, and parallel lists all entities before any attributes instead of interleaving them as in capitals. We include two baselines for comparison: replacing $\Delta^{\mathrm{src}}(k)$ with the zero vector (“Zeros”), or picking a randomly oriented difference vector as in Table 1 (“Random”). Both lead to chance accuracy. See appendix D for tasks details.
```

## Method

The source computes the difference vectors of the source task as in its mean intervention (Section 4.1), subtracts the target task's difference vectors from each target-task entity and attribute activation so that accuracy is near chance, and adds the source-task difference vectors back. It measures the mean median-calibrated accuracy and mean log probability on a three-pair ($n=3$) capitals target; Table 2 gives the values for each source task and both baselines. The shapes and fruits tasks use one-token colors, shapes and foods; the bios task has attributes several tokens long, which the paper notes makes attribute interventions less likely to work.

## Remarks

The result is an observation on LLaMA-30b with capitals as the target task. The source says the transfer suggests a task-agnostic subspace reserved for binding vectors, not that every task shares one exact vector.
