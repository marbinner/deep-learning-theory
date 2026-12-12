---
type: result
summary: A crosscoder of three models of increasing size, factorized once into four components, roughly covers the early and late layers of all the models and separates the middle layers of the small model from the large two.
rigor: empirical
provenance: published
source: "[[Lindsey et al. 2024]]"
locator: "Section 4.4"
assumes: ["[[Crosscoder]]"]
unreported: [data, target, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

An acausal [[Crosscoder]] trained on ten evenly spaced layers of each of three models of increasing size produces, for each feature, a vector of its decoder norms over the 3 models $\times$ 10 layers pairs. A nonnegative matrix factorization of these norm vectors, run once with four components, gives — roughly — one component covering the early layers of all the models and another the later layers of all of them, and two covering the middle layers of the smallest model and of the larger two respectively, which the source reads as suggesting that qualitatively new representations emerge in middle layers as scale increases.

```quote
For each feature, we measured the norm of its decoder in each (layer, model) pair (producing a 3 models × 10 layers = 30-dimensional vector for each feature). We then applied nonnegative matrix factorization to these norm vectors across all features. The NMF components provide a window into which (layer, model) pairs tend to share features, and also which features contribute to this shared structure. [...] Roughly, one of the components covers the early layers of all the models, and another covers later layers of all the models. The other two components cover the middle layers of the smallest model and the larger two models, respectively. This suggests that qualitatively new representations emerge in middle model layers as model scale increases.
```

## Method

The three models are not named by the source, and neither are their sizes, the data their activations come from, the dictionary size, or the number of NMF components chosen for the report. The source describes normalizing each layer's activations before training, so that each layer contributes comparably to the loss, for its cross-layer experiment on an 18-layer model (Section 3.1), and does not say whether the three-model experiment used it. The source says the analysis is in very preliminary stages and reports one NMF run with four components.

## Remarks

- The source does not name the three models or their sizes; the comparison is across scale, and the finding is one of the few quantitative statements the note makes about it.
- The components are read off a plot of the factorization; the source does not report a numerical criterion for which (layer, model) pairs belong to which component.
- The source frames the result as a suggestion rather than a finding, and leaves the qualitative exploration of the features responsible for the difference to future work.