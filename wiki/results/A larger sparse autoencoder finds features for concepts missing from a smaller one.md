---
type: result
summary: In Claude 3 Sonnet, the 4M and 34M sparse autoencoders contain features for concepts absent from the 1M one, such as a group of earthquake features.
rigor: empirical
provenance: published
source: "[[templeton2024scaling]]"
locator: "Section 3.1.1"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
unreported: [data, initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Sparse autoencoders]]"]
review: draft
---

In the sparse autoencoders of Claude 3 Sonnet with 1M, 4M and 34M features, the larger autoencoders contain features that represent concepts not captured by features in the smaller autoencoders. The source gives as an example a group of earthquake features in the 4M and 34M autoencoders that has no analog in the inspected neighborhood of the 1M autoencoder, nor any related feature among its nearest neighbors. Its Section 3.2 also reports increasing coverage of concepts as the number of features of the dictionary increases.

```quote
In addition to feature splitting, we also see examples in which larger SAEs contain features that represent concepts not captured by features in smaller SAEs. For instance, there is a group of earthquake features from the 4M and 34M SAEs that has no analog in this neighborhood in the 1M SAE, nor do any of the nearest 1M SAE features seem related.
```

## Method

The three autoencoders have 1,048,576, 4,194,304 and 33,554,432 features and are applied to the middle-layer residual stream of Claude 3 Sonnet. Features are compared across sizes by the cosine similarity of their directions and by the interpretations of their maximally activating examples. For concept coverage, the source asks the model a prompt naming a concept, takes the five features that activate most strongly, obtains explanations with an automated interpretability pipeline, and has a human rater judge whether the concept is the most important part of the explanation. It reports that about 60% of the London boroughs have a corresponding feature in the 34M autoencoder, which has about 12 million alive features.

## Remarks

This result is qualitative evidence that a wider dictionary can find a concept that a narrower one misses; it does not show that the same concept was present in the 1M dictionary in a distributed form. The source notes that a concept without a dedicated feature may still be represented compositionally by several related features. The relation between concept frequency and the dictionary size at which a feature appears is stated in [[The dictionary size at which a sparse autoencoder finds a concept tracks the frequency of the concept]]. The paper does not report its training data mixture precisely, the initialization of the autoencoders, or their training regime.
