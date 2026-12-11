---
type: result
summary: On 20 prompts, the influence of one feature on another in an attribution graph has a Spearman correlation of 0.72 with the effect on the target feature of ablating the source feature.
rigor: empirical
provenance: published
source: "[[Ameisen et al. 2025]]"
locator: "Evaluating Mechanistic Faithfulness, and Appendix: Validating Feature-to-feature Influence"
assumes: ["[[Cross-layer transcoder]]", "[[Cross-layer transcoders are trained with a tanh sparsity penalty]]", "[[Cross-layer transcoder parameters are initialized uniformly]]", "[[Next-token prediction on text]]"]
architectures: ["[[Transformers]]"]
unreported: [data, algorithm, regime]
about: ["[[Attribution graphs]]"]
review: draft
---

On a sample of 20 prompts, the [[Influence of a node in an attribution graph|influence]] of one feature on another, read off the [[Attribution graph]], has a Spearman correlation of 0.72 with the effect on the target feature's activation of ablating the source feature. The influence is computed from the absolute edge weights of the graph, and the ablation effect is the change in the target's activation, normalized by its original value and taken in absolute value. The source reports the same comparison for a node's influence on the logits, where influence is a better predictor of the effect of ablating the feature than the direct edge weight or the activation magnitude.

```quote
We can use edges in the attribution graphs to estimate the influence features should have on each other. [...] To estimate the extent to which this happens in our graphs, we measure how often perturbations have the expected effect by ablating every feature in the graph, and recording the activation of features downstream of it. [...] When averaged over a dataset of 20 prompts, we find a Spearman correlation of 0.72 between the influence of a source feature on a target feature as described by the graph, and the effect of ablating said feature on the target feature’s activation (where we normalize by the original activation and take the absolute value since influence is unsigned).
```

## Method

The experiment ablates every feature in the graph of a prompt and records the activation of the features downstream of it, on a dataset of 20 prompts. The source does not name the model in this appendix; the paper's experiments are on its 18-layer model. The ablation is done by constrained patching over the range from the feature's encoder layer to two layers after it, so that the intervention does not have second-order effects within the patched range. The influence of the source feature on the target is the corresponding entry of the indirect influence matrix. The source says the choice of the patched range is arbitrary. It does not report which dataset the 20 prompts come from, which dictionary they were run on, or the optimizer that trained the dictionary.

## Remarks

- The correlation is a rank correlation over pairs of features, not a statement that the graph predicts the size of every effect: the source's scatter plots show pairs with large influence and no ablation effect, and pairs with low influence and a large effect, though it reports that these are relatively few.
- The source says that direct feature-feature effects are nearly forced to be confirmed in a steering experiment when attention patterns are frozen, because the edge weight is the linear effect of the source decoder on the target encoder. What the correlation tests is the graph's account of the effects that follow downstream of the direct one.
- The companion result on the node-to-logit influence is in the same section of the source, and the source reports that node influence is the best of the three predictors it compares.
