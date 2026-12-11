---
type: result
summary: In a tied-weight autoencoder with a ReLU hidden layer trained on sparse features, neurons shift from monosemantic to polysemantic as the features become sparser, and both kinds coexist in the same model.
rigor: empirical
provenance: published
source: "[[elhage2022superposition]]"
locator: "Superposition in a Privileged Basis"
assumes: ["[[Sparse independent features]]"]
unreported: [target, architecture, initialization, algorithm, regime]
shows: ["[[Polysemanticity]]"]
models: ["[[Toy model of superposition]]"]
about: ["[[Polysemanticity]]"]
review: draft
---

Consider an autoencoder that embeds the feature vector $x$ in a hidden layer of $m$ ReLU units and reconstructs it from the hidden activations, with the embedding matrix $E \in \mathbb{R}^{m \times N}$. The hidden layer of units gives the model a privileged basis, so a unit is *monosemantic* when it responds to a single feature and *polysemantic* when it responds to several. The features are [[sparse independent features]] with a common sparsity $\pi_0$ and a common importance, the model is trained to minimize the importance-weighted mean squared error, and the paper trains each model repeatedly and shows the solution with the lowest loss.

In models of $N = 10$ features and $m = 5$ units, as the sparsity $\pi_0$ increases the solutions shift from monosemantic neurons to polysemantic ones: at low sparsity the features each occupy a unit of their own, and at high sparsity the units mix features. Both kinds of neuron coexist in the same model over ranges of the sparsity, and the paper reports that the shift looks like a neuron-level phase change mirroring the feature-level phase changes of the [[Superposition (definition)|superposition]] regime. The polysemantic solutions are structured and neuron-aligned: features correspond to sets of neurons, and the neurons pass from representing one feature, to a few, to gradually more.

```quote
The most important thing to pay attention to is how there's a shift from monosemantic to polysemantic neurons as sparsity increases. Monosemantic neurons do exist in some regimes! Polysemantic neurons exist in others. And they can both exist in the same model! Moreover, while it's not quite clear how to formalize this, it looks a great deal like there's a neuron-level phase change, mirroring the feature phase changes we saw earlier. [...] They transition from monosemantic, to only representing a few features, to gradually representing more.
```

## Method

The paper trains the model at a range of sparsity values, drawing 1000 models at each value and visualizing the one with the lowest loss. It colours features in a stacked bar plot of the weights by whether they are in superposition, and neurons by whether they store more than one feature, and reads the shift off these plots. The text gives the data distribution and the model but not the optimizer or the number of training steps.

## Remarks

The paper flags a weakness of this toy model: the model has no use for the ReLU hidden layer except to limit how it can encode information, and given any chance it circumvents it, for example by setting the hidden biases positive so that the units behave linearly. It introduces in the next section the absolute-value model of [[Networks can compute in superposition]], which needs the ReLU and so does not have this issue. The paper says it is unclear how much of the neuron structure of these solutions generalizes to real models, though it reports that real networks show both polysemantic and cleanly interpretable neurons, often in the same layer.