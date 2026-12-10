---
type: assumption
summary: A training sequence is bursty when the query class appears three times in its context, and the fraction of bursty sequences in the training set measures how bursty the data is.
axis: data
source: "[[chan2022data]]"
locator: "Section 2.1"
review: draft
---

The training set is a mixture of bursty and non-bursty sequences, each of them a sequence of eight image-label pairs followed by a query image, as in the training sequences of [[chan2022data]]. A sequence is **bursty** when the image class of its query appears three times in the context; to keep the model from outputting the most common label of the sequence, a second image-label pair also appears three times in the context of a bursty sequence. A non-bursty sequence has its image-label pairs drawn uniformly at random. The degree of burstiness of the data is the proportion of bursty sequences in the training set, which the source varies and writes as `p(bursty)`.

> [!notation]
> - $\beta$ — the proportion of bursty sequences in the training set: the degree of burstiness.

```quote
In our standard experiments, we trained the model on a mixture of ‘bursty’ and ‘non-bursty’ sequences. In the bursty sequences, the query class appeared 3 times in the context. [...] For the non-bursty sequences, the image-label pairs were drawn randomly and uniformly from the full Omniglot set. We can continuously vary the overall degree of burstiness in a dataset by changing the proportion of ‘bursty’ vs ‘non-bursty’ sequences.
```

## Remarks

- The condition is on the training data only: the evaluation sequences are the same for every level of $\beta$.
- The source measures burstiness within the context window, as in natural language; it does not study the order of classes over the whole training set.
- The condition says nothing about how many classes there are; the findings of [[chan2022data]] need burstiness and a large number of rarely occurring classes together, the latter being [[Many rare classes]].
