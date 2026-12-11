---
type: result
summary: The four corpora of the BERT analysis are separated by a linear classifier in the sentence-embedding space, so the top activating sentences of one direction come from different regions on different corpora.
rigor: empirical
provenance: published
source: "[[bolukbasi2021interpretability]]"
locator: "Section 5.1"
assumes: ["[[English sentence corpora]]"]
unreported: [target, objective, initialization, algorithm]
architectures: ["[[Transformers]]"]
explains: ["[[Interpretability illusions]]"]
review: draft
---

Project the sentences of [[English sentence corpora]] to [[BERT]]'s final-layer `[CLS]` embedding, and the four corpora occupy largely distinct regions of the space: a UMAP projection shows the sentences clustering by corpus, and a linear classifier trained on the embeddings separates the four corpora with high accuracy. The paper's measure of the overlap is that 38% of the ranges of the top ten activations of a direction overlap between pairs of corpora. The consequence for a reader of top activating sentences is that the ten sentences of one direction come from a different region — and so a different topic — on each corpus, although their projections on the direction are similarly large.

```quote
Our exploratory visualization shows that sentences cluster neatly by dataset (Figure 1). Our linear SVM is also able to distinguish between the datasets with high accuracy (Figure 4).
```

## Method

The embeddings are those of [[The concept suggested by a BERT neuron changes with the corpus]]: BERT-base uncased with no fine tuning, and the final-layer hidden state of the `[CLS]` token, unnormalized. The visualization is a UMAP projection of the 624,712 sentence embeddings, coloured by corpus. The classifier is a linear support vector machine trained to tell the four corpora apart from the embeddings alone. The paper reports that 38% of the ranges of the top ten activations of a direction overlap between pairs of corpora, over all pairs of corpora and all neurons, without defining the measure further.

## Remarks

The statement is about the corpora of this analysis, not about text corpora in general: the paper also says that the four are relatively idiosyncratic slices of English. The paper reports a confusion matrix for the classifier and does not say that it was evaluated on held-out sentences. The paper notes that the separability agrees with earlier work that used BERT representations to identify the dataset a sentence came from.
