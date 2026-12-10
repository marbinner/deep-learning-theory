---
type: result
summary: In BERT, the ten sentences that most strongly activate one neuron share a clear pattern on each of four corpora, and the pattern changes with the corpus.
rigor: empirical
provenance: published
source: "[[bolukbasi2021interpretability]]"
locator: "Sections 1, 3 and 4"
assumes: ["[[English sentence corpora]]"]
unreported: [target, objective, initialization, algorithm]
architectures: ["[[Transformers]]"]
shows: ["[[Interpretability illusions]]"]
review: draft
---

Give BERT-base uncased the sentences of [[English sentence corpora]], take the final-layer `[CLS]` embedding of each sentence as its vector, and read a neuron as the direction of one coordinate of that vector: the neuron's top activating sentences are the ten whose embeddings have the largest projection on it. On each corpus most of these sets share a clear pattern — nested quotations on Quora question pairs, military history and census figures on QNLI, direct statements of fact and television shows on Wikipedia, quoted speech and interpersonal relationships in books — and the pattern changes with the corpus: for a fixed neuron the annotators found on average 2.5 distinct patterns across the four corpora, and more than 80% of the sets of ten top activating sentences contained a pattern, against 14% of sets of ten sentences drawn at random. The same neuron therefore suggests different concepts to readers who look at different corpora, so the concept read off it is not a property of the neuron alone.

```quote
Each set of sentences was annotated by two annotators. [...] We found that more than 80% of top activating sentences contained patterns (Table 2). [...] Nevertheless, the annotations of top activating sentences often changed dramatically depending on which dataset the sentences were drawn from. In fact, for each neuron we measured on average 2.5 distinct patterns across QQP, QNLI, Wiki, and Books (Figure 2).
```

## Method

The model is the BERT-base uncased checkpoint of the HuggingFace Transformers library, with no fine tuning. Each sentence is passed through the model and its embedding is the final-layer hidden state of the `[CLS]` token, unnormalized. A neuron is a basis vector of the 768-dimensional embedding space, and a direction is any vector in it; the top activating sentences are those with the largest inner product with it. Two annotators, who knew the corpus but not whether the sentences came from a neuron, a random direction or a random draw, marked whether a set of ten sentences contained a property shared by at least three of them. The corpus means are over 25 neurons, 33 random directions and 29 random sets; the number of distinct patterns per neuron is counted by hand across the four corpora.

## Remarks

The paper's running example is neuron 221 of layer 12: song titles on Quora question pairs, historical events on QNLI, and actions with objects in books. Its Tables 1 and 2 are numbered the other way round in the rendered text: the annotation counts are in the table captioned "Table 1", while the sentence in the paper points to "Table 2". This note follows the numbers, not the labels.

The paper does not test a second checkpoint or a second model, and it reports the earlier layers only informally. See [[Random directions in BERT's embedding space look as interpretable as neurons]] for the control that shows the pattern is not specific to neurons.
