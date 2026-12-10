---
type: result
summary: In Claude 3 Sonnet's sparse autoencoders, the frequency at which a concept becomes more than half likely to have its own feature is slightly below the inverse of the number of alive features.
rigor: empirical
provenance: published
source: "[[templeton2024scaling]]"
locator: "Section 3.2"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, regime]
about: ["[[Sparse autoencoders]]"]
review: draft
---

For the 1M, 4M and 34M feature sparse autoencoders of Claude 3 Sonnet, whether a concept has a feature of its own is tied to its frequency in the training text: for each of the four categories of concept the source studies — chemical elements, cities, animals, and fruits and vegetables — the frequency at which the dictionary becomes more than 50% likely to include a feature for the concept is consistently slightly lower than the inverse of the number of alive features, and the curves for the three dictionary sizes approximately overlap when the frequency is rescaled by that number.

```quote
Notably, for each of the three runs, the frequency in the training data at which the dictionary becomes more than 50% likely to include a concept is consistently slightly lower than the inverse of the number of alive features (the 34M model having only about 12M alive features).
```

## Method

The source chooses 100 to 200 concepts from each of four categories — elements, cities, animals, and fruits and vegetables — that are expressed by a single word with few other common meanings and that span a wide range of frequencies. For each concept it asks the model a prompt naming it, takes the five features that activate most strongly, asks an automated interpretability pipeline for explanations of them, and has a human rater judge whether the explanation gives the concept as the most important part of the feature. The frequency of a concept in the training data is measured by the number of occurrences of the word with spaces on either side. The proportion of concepts with a feature is then plotted against that frequency for each of the three autoencoders.

## Remarks

The source says that the autoencoders are trained on a data mixture very similar to the model's pretraining data, so it is unclear how far the relation is to the frequency in the model's training data rather than in the autoencoder's training data. It notes that not having a feature for a concept does not mean the model's activations carry no information about it, since several related features can name a concept together. The relation is a correlation across concepts and categories, not a mechanism.