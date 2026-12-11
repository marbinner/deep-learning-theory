---
type: result
summary: In a toy model of compressed computation, APD learns one parameter component per input feature even though the computations share neurons, and ablating the components of an inactive feature barely changes the output.
rigor: empirical
provenance: published
source: "[[braun2025apd]]"
locator: "Section 3.2"
assumes: ["[[Sparse uniform feature inputs]]", "[[Toy model of compressed computation]]", "[[Mechanistic description length objective]]", "[[Attribution-based Parameter Decomposition (definition)]]"]
unreported: [target, initialization, regime]
about: ["[[Parameter decomposition]]"]
review: draft
---

In the [[Toy model of compressed computation]], a residual MLP with a width-$50$ layer computes $100$ piecewise-linear functions $y_i = x_i + \varphi(x_i)$ of sparse features on $[-1,1]$, so more functions than it has neurons, and the neurons that compute one function also contribute to others. Attribution-based Parameter Decomposition (APD) nevertheless learns one parameter component per input feature: for each feature there is a component that uses the same neurons to compute its function as the target model does, and the neuron contributions of the component replicate the target's, without the interference terms from other features that a single component filters out. The components are also mostly specialized: ablating the components that are not responsible for the active feature barely changes the model's output, while ablating the components that are responsible raises the loss a lot. Some components, however, partially represent secondary features. [[bushnaq2025spd]] decompose the same model and find the same one-component-per-feature structure in the input matrix, and read the output matrix as a single full-rank component rather than as APD's one component per feature.

```quote
Despite the target model computing more functions ($100$) than it has neurons ($50$), we find that APD can indeed learn parameter components that each implement $y_{i}=x_{i}+\text{ReLU}(x_{i})$ for unique input dimensions $i\in\{0,\cdots,99\}$. [...] We see that, for each input feature, there is a corresponding parameter component that uses the same neurons to compute the function as the target model does.
```

## Method

The target model is the [[Toy model of compressed computation]]: a residual stream of width $1000$, one MLP layer of width $50$, a fixed random embedding with unit-norm rows and its transpose as the unembedding, trained with a mean squared error loss. APD is trained with $130$ components so that $100$ can survive the deaths that occur during training. The match between a component and a feature is measured by neuron contributions, the elementwise product of how strongly a neuron reads from the feature and how strongly its output influences that feature's label. Specialization is tested by a causal-scrubbing-style ablation: on a one-hot input, half of the components are ablated, excluding those responsible for the active feature (scrubbed) or including them (anti-scrubbed), and the mean squared error against the target is compared.

## Remarks

- The result is an empirical observation on a toy model with a known ground truth, not a theorem; the paper says challenges remain before APD can be applied to real-world models.
- The shrinkage seen in the toy model of superposition also appears here, and part of it is attributed to batch top-$k$ forcing some batches to activate more components than the input has features.
- Some components partially represent secondary input feature computations, which makes the distributions of the scrubbed and anti-scrubbed losses bimodal; the paper says better hyperparameters or rank-one components could improve this.
- [[bushnaq2025spd]] report that SPD finds a cleaner decomposition of the output matrix, one full-rank component whose subcomponents all co-activate, and attribute APD's per-feature decomposition of the output matrix to a poorly chosen top-$k$.