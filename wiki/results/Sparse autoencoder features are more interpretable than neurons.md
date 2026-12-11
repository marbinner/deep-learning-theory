---
type: result
summary: In Claude 3 Sonnet, a random selection of sparse-autoencoder features is significantly more interpretable than a random selection of MLP neurons.
rigor: empirical
provenance: published
source: "[[templeton2024scaling]]"
locator: "Section 2.3"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, regime]
about: ["[[Sparse autoencoders]]"]
review: draft
---

In the 1M-feature sparse autoencoder of Claude 3 Sonnet, the features are more interpretable than the model's MLP neurons: for 82% of a random subset of features, the most correlated neuron in all preceding layers has a correlation of 0.3 or smaller, and the explanations of a random selection of 100 features predict their held-out activations significantly better than the explanations of 100 random neurons. The features are also significantly more specific: an automated rubric that scores how well an explanation matches the text on which a feature fires rates a random selection of features above a random selection of the neurons of the previous layer.

```quote
To address this question, for a random subset of the features in our 1M SAE, we measured the Pearson correlation between its activations and those of every neuron in all preceding layers. [...] for 82% of our features, the most-correlated neuron has a correlation of 0.3 or smaller.

[...]

To quantify this difference, we first compared the interpretability of 100 randomly chosen features versus that of 100 randomly chosen neurons. [...] We find that activations of a random selection of SAE features are significantly more interpretable on average than a random selection of MLP neurons.

[...]

We additionally evaluated the specificity of random neurons and SAE features using the automated specificity rubric above. We find that the activations of a random selection of SAE features are significantly more specific than those of the neurons in the previous layer.
```

## Method

The autoencoder has 1,048,576 features and is trained on the middle-layer residual stream of Claude 3 Sonnet, a finetuned production language model. The interpretability measure is the one of the source's earlier work: a language model writes an explanation of a feature from its top-activating text, predicts the feature's activations on held-out text from the explanation, and the score is the correlation between the predicted and the actual activations; the same procedure is applied to neurons. Specificity is scored by [[Claude 3 Opus]] on a four-point rubric, from 0 for text unrelated to the explanation to 3 for text that the explanation cleanly identifies, on about 1,000 activations per feature.

## Remarks

The model is proprietary, and the source does not report the text on which the autoencoder is trained. The correlation measure is over a random subset of the features of the 1M autoencoder, and the semantic comparison is by manual inspection of the best-matching neurons. The result is about the middle-layer residual stream of one production model; it does not say that a sparse autoencoder recovers every feature of the model, which the source says it does not.