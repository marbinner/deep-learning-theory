---
type: definition
kind: procedure
summary: An evaluation of in-context learning in which the context holds four examples of each of two classes whose labels are re-assigned per sequence, and the query comes from one of them.
axis: data
source: "[[chan2022data]]"
locator: "Section 2.3"
review: draft
---

The **Four-shot two-way in-context evaluation** of [[chan2022data]] measures in-context learning: the context is a random ordering of two different image classes with four examples each, and the query is randomly selected from one of the two classes — a 4-shot 2-way problem, in few-shot nomenclature. Unlike in training, where the labels are fixed across all sequences, the labels for these two classes are randomly re-assigned for each sequence: one class is assigned to 0 and the other to 1. Because the labels are re-assigned per sequence, the model must use the context in the current sequence to predict the label of the query. Unless stated otherwise, the evaluation is on holdout image classes that were never seen in training.

```quote
To measure a trained model’s ability for in-context few-shot learning, we used a standard few-shot setup. The context consisted of a random ordering of 2 different image classes with 4 examples each, and the query was randomly selected from one of the two image classes (a ‘4-shot 2-way’ problem, in few-shot nomenclature). Unlike in training, where the labels were fixed across all sequences, the labels for these two image classes were randomly re-assigned for each sequence.
```

## Remarks

- The model is always required to perform a full multi-class classification over all possible output labels, as in training, but few-shot accuracy is computed by considering the model outputs only for the two labels seen in the sequence, with chance at $1/2$; this ensures that performance above chance cannot come from randomly selecting one of the labels from the context (Section 2.3 of [[chan2022data]]).
- The model is evaluated on novel image classes, but not on novel labels: the labels 0 and 1 were seen in training (Appendix B of [[chan2022data]]). The source argues that this makes in-context learning more difficult for the model, since it must overcome the image-label associations learned in training.
- Evaluating on classes seen in training, rather than holdout classes, gives very similar results with slightly higher performance (Appendix C.3 of [[chan2022data]]).
