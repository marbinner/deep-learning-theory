---
type: definition
kind: object
summary: The task of classifying an IMDb movie review as positive or negative from its text, with the most common words removed and the text normalised.
axis: [data, target]
source: "[[mingard2021sgd]]"
locator: "Section 3.2"
review: draft
---

**IMDb sentiment classification** is the task of assigning to a movie review from the IMDb dataset one of two labels, positive or negative, from the text of the review. The experiments of [[mingard2021sgd]] remove the most common words, normalise the text, and use a training set of 45,000 reviews and a test set of 50.

```quote
IMDb movie review dataset: We take the IMDb movie review dataset from Keras. The task is to correctly classify each review as positive or negative given the text of the review. We preprocess the set by removing the most common words and normalising.
```

## Remarks

- The task fixes both the data and the target, because the labels are part of the dataset: an input is a review and its label is its sentiment.
- The source uses the version of the dataset and the preprocessing of a public notebook, whose address it gives in Section 3.2.
