---
type: result
summary: In Claude 3 Sonnet, a San Francisco feature of the 1M-feature sparse autoencoder splits into two features in the 4M one and eleven finer features in the 34M one.
rigor: empirical
provenance: published
source: "[[templeton2024scaling]]"
locator: "Section 3.1.1"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, regime]
about: ["[[Sparse autoencoders]]"]
review: draft
---

In Claude 3 Sonnet, the sparse autoencoders of increasing dictionary size find features that are geometrically close and semantically related to a feature of a smaller autoencoder but more specific: a feature of the 1M-feature autoencoder that responds to San Francisco splits into two features in the 4M-feature autoencoder and into eleven fine-grained features in the 34M-feature one. The source reports this as **feature splitting**, and reports also the converse: a larger autoencoder contains features for concepts that no feature of the smaller one covers, such as a group of earthquake features in the 4M and 34M autoencoders that has no analog in this neighbourhood of the 1M autoencoder, nor any related feature among its nearest neighbours.

```quote
We also find evidence of feature splitting [11], a phenomenon in which features in smaller SAEs “split” into multiple features in a larger SAE, which are geometrically close and semantically related to the original feature, but represent more specific concepts. For instance, a “San Francisco” feature in the 1M SAE splits into two features in the 4M SAE and eleven fine-grained features in the 34M SAE.
```

## Method

The three autoencoders have 1,048,576, 4,194,304 and 33,554,432 features, are trained on the middle-layer residual stream of Claude 3 Sonnet, and are compared by the cosine similarity of their feature directions. The neighborhood of the San Francisco feature is inspected in each autoencoder, and features are matched across sizes by their geometry and their interpretations. The source also measures the coverage of concepts by asking the model for a concept and scoring whether an automated explanation of one of the top five activating features names it; the coverage of the London boroughs is about 60% in the 34M autoencoder.

## Remarks

The source says that the larger autoencoders are incomplete descriptions of the model: the 34M autoencoder has about 12 million alive features, and it does not contain a feature for every concept the model can name. The relation between a concept's frequency in the training text and the dictionary size at which a feature for it appears is reported in the source's Section 3.2: the frequency at which the dictionary becomes more than half likely to include a concept is slightly below the inverse of the number of alive features, and the curves for the three dictionary sizes approximately overlap when the frequency is rescaled by that number.