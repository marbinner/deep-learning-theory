---
type: result
summary: In the ReLU output model trained on correlated or anticorrelated feature sets, correlated features prefer orthogonal local bases, then positive interference, and finally collapse to a principal component as capacity runs out.
rigor: empirical
provenance: published
source: "[[elhage2022superposition]]"
locator: "Correlated and Anticorrelated Features"
assumes: ["[[Correlated and anticorrelated feature sets]]", "[[Superposition with a ReLU output model (definition)]]", "[[Importance-weighted squared reconstruction error]]"]
unreported: [target, initialization, algorithm]
review: draft
---

In the [[Superposition with a ReLU output model (definition)|ReLU output model]] trained on [[Correlated and anticorrelated feature sets|correlated or anticorrelated feature sets]], the source reports an order of preferences for how correlated features are arranged in superposition. The model first prefers to represent correlated features orthogonally in separate local factors with no interaction; when that fails, it arranges them close together so that their interference is positive rather than negative; when there is not enough capacity to represent all features of a correlated set, it collapses them and represents their principal component instead. For anticorrelated features it reports the opposite preference: the model prefers them to interfere, especially with negative interference, ideally as antipodal pairs. The paper presents these as empirical phenomena in small ReLU output models, not as a theorem.

```quote
The behavior seems to be quite nuanced, with a kind of "order of preferences" for how correlated features behave in superposition. The model ideally represents correlated features orthogonally, in separate tegum factors with no interactions between them. When that fails, it prefers to arrange them so that they're as close together as possible – it prefers positive interference between correlated features over negative interference. Finally, when there isn't enough space to represent all the correlated features, it will collapse them and represent their principal component instead!
Conversely, when features are anti-correlated, models prefer to have them interfere, especially with negative interference. We'll demonstrate this with a few experiments below.
```

## Method

The source trains small tied-weight ReLU output models on synthetic features grouped into correlated sets, where all features of a set share the zero/nonzero draw, and anticorrelated sets, where at most one feature of the set is active. In a correlated set, each feature is zero with probability $\pi_0$ and otherwise the features are independently uniform on $[0,1]$; in an anticorrelated set, the whole set is zero with probability $\pi_0$, and otherwise one feature chosen uniformly is uniform on $[0,1]$ and the others are zero. It visualizes the learned feature directions in two latent dimensions and reports the order of preferences above. In a second experiment it trains six features organized into three correlated pairs and varies the sparsity, observing a hexagon with correlated pairs side by side in the very sparse regime and progressive collapse toward the principal components as sparsity decreases, until in the dense regime the solution becomes equivalent to PCA. It also trains larger models with two correlated sets and observes local almost-orthogonal bases. The source does not report the optimizer, initialization or number of training steps in the extracted text.

## Remarks

- The experiment changes the correlation law and sparsity, but it does not construct two feature distributions with the same marginals and pairwise covariances and different higher-order co-activation; the correlated sets are special distributions in which pairwise covariance already encodes the shared activity indicator.
- The source writes `S` for the zero probability and uses uniform active values on $[0,1]$; its [[Correlated and anticorrelated feature sets]] are a special case of [[Sparse independent features]] in which the independence assumption is dropped.
