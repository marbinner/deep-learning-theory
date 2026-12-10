---
type: definition
kind: object
summary: A training sequence of eight Omniglot image-label pairs followed by a query image, on which a model is trained to predict the label of the query.
axis: data
source: "[[chan2022data]]"
locator: "Section 2.1"
review: draft
---

The **Bursty Omniglot image-label sequences** are the training sequences of [[chan2022data]]: each has 17 elements, the first 16 of which form the context of eight image-label pairs, each image always followed immediately by its label, and the final element is the query image, whose label the model is to predict. The images come from the Omniglot dataset, a standard image-label dataset for few-shot learning, and the labels are the integer labels fixed to the classes across training ([[Fixed label for each class across training]]). A sequence is bursty when the query class appears three times in the context ([[Bursty training sequences]]); the rest are drawn uniformly at random.

```quote
The training data consisted of sequences of images and labels (Fig 1(b)). The first 16 elements of each sequence comprised the ‘context’, and consisted of 8 image-label pairs (where each image was always followed immediately by its corresponding label). The final element was the ‘query’ image, and the aim of the model was to predict the correct label for the query.
```

## Remarks

- The condition on the data of the findings of [[chan2022data]] is this sequence format together with the distributional properties the source varies: burstiness, the number of classes, the skew of the class distribution, and the dynamism of the item meanings.
- The source varies the number of classes from 100 to 1600, and to 12800 by rotating and flipping the images, so the number of classes is a property of the training set, not of the sequence format.
- The same sequence format is used for both evaluations, in-context and in-weights; what differs is the distribution over classes and labels at evaluation time ([[Four-shot two-way in-context evaluation]], [[In-weights evaluation of trained classes]]).
