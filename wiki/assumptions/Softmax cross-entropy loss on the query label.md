---
type: assumption
summary: Training reduces the softmax cross-entropy loss on the prediction for the query image, a classification over the labels of the training classes.
axis: objective
source: "[[chan2022data]]"
locator: "Section 2.2"
review: draft
---

The model is trained on the softmax [[Cross-entropy loss|cross-entropy]] loss on the prediction for the final (query) image of each training sequence: a classification over the labels that the training classes carry. The recurrent models of Section 3.3 of the source use the same loss.

```quote
These embedded tokens were passed into a causal transformer model (Fig 1(a)) (Vaswani et al., 2017). Unless stated otherwise, we used a transformer with 12 layers and embedding size 64. The model was trained on a softmax cross-entropy loss on the prediction for the final (query) image.
```

## Remarks

- The loss is computed only on the query image, not on the context pairs: the context is given, and only the label of the query is predicted.
- The source states the objective as "a softmax cross-entropy loss on the prediction for the final (query) image" (Section 2.2), and reports no other term in it.
- The same loss is used for the in-context and the in-weights evaluation: the model is always trained to perform multi-class classification over all labels seen in training (Appendix C.4 of [[chan2022data]]).
