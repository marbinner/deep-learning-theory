---
type: result
summary: The patterns annotators find among the top activating sentences of a BERT direction come from local clustering in the embedding space, which the paper measures by a locality score that is higher for directions called meaningful.
rigor: empirical
provenance: published
source: "[[bolukbasi2021interpretability]]"
locator: "Section 5.2.1, Table 5"
assumes: ["[[English sentence corpora]]"]
unreported: [target, objective, initialization, algorithm]
architectures: ["[[Transformers]]"]
explains: ["[[Interpretability illusions]]"]
review: draft
---

For a fixed direction in BERT's sentence-embedding space, let $D_{\text{top}}$ be the distances between the ten sentences whose embeddings have the largest projection on it, and $D_{\text{nearest}}$ the distances from each of those sentences to its ten nearest neighbours in the full embedding space. Their overlap, measured as the intersection over union of the two distance histograms, is the direction's *locality score*: it is high when the top activating sentences are already neighbours of one another, before the direction is applied. The score is significantly higher for the directions the paper's annotators called meaningful than for the ones they called meaningless, with a mean of 0.026 against 0.010 over all corpora, a pooled p-value of 0.0004, and per-corpus p-values between 0.009 and 0.090. The paper's reading is that sentences about a topic sit near one another without any direction along which the topic becomes more prevalent, so a direction that points into such a cluster picks out the topic without encoding it.

```quote
Table 5 shows that the locality scores for meaningless neurons are indeed significantly lower than for meaningful neurons. This means that the patterns found among top activating sentences arise primarily from local geometry.
```

> [!notation]
> - $D_{\text{top}}$ — the distances between the ten top activating sentences of a direction.
> - $D_{\text{nearest}}$ — the distances from a top activating sentence to its ten nearest neighbours in the embedding space.

## Method

The setting is that of [[The concept suggested by a BERT neuron changes with the corpus]]: [[BERT]]-base uncased, the unnormalized final-layer `[CLS]` embedding of each sentence, and ten sentences per direction as in the annotation. For each top activating sentence the paper takes its ten nearest neighbours by inner product in the full embedding space, and forms three sets of inner products: between the top activating sentences and their neighbours, among the top activating sentences themselves, and between the top activating sentences and ten sentences drawn at random. The locality score is the histogram intersection over union of the first two sets. It is computed per direction, over the directions the annotators labelled, and compared between the meaningful and the meaningless ones; the paper reports the mean and the p-value for all corpora together and for each corpus, without naming the test.

## Remarks

Two of the four per-corpus p-values are above 0.05, so the evidence is strongest in the pooled comparison. The paper states the analysis cannot tell a local concept from a global one when the two produce the same neighbourhood, and says that for the directions whose meaning changes across corpora the local explanation is the one that survives, since a global direction would have to mean the same thing on every corpus (Section 5.2.1). The locality score is computed per direction, over the labelled directions, and compared between the meaningful and the meaningless ones.
