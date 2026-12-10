---
type: definition
kind: procedure
summary: An evaluation of in-weights learning in which the context classes are selected without replacement with their training labels, so the query has no support in the context.
axis: data
source: "[[chan2022data]]"
locator: "Section 2.3"
review: draft
---

The **In-weights evaluation of trained classes** of [[chan2022data]] measures in-weights learning: the evaluation sequences consist of image classes that were selected uniformly without replacement, with the same labels that were used in training. Because the classes are forced to be unique within each sequence, the query has no support in the context, so the only way for the model to correctly predict its label is to rely on information stored in the model weights. The correct query label can be any of the labels seen in training, so chance is usually $1/1600$.

```quote
To measure in-weights learning of trained classes in a model, evaluation sequences consisted of image classes that were selected uniformly without replacement, with the same labels that were used in training (Fig 1(d)). Because the image classes were forced to be unique within each sequence, the query had no support in the context. Thus, the only way for a model to correctly predict the label was to rely on information stored in the model weights.
```

## Remarks

- The chance level is the number of labels seen in training, not two: with 1600 training classes the chance is $1/1600$, and the source says "usually" because it depends on the number of classes.
- This evaluation holds the training labels fixed, so a model can do well on it only by memorizing the image-label associations of training: it is the measure against which the [[Four-shot two-way in-context evaluation]] is contrasted.
- In the experiments of Section 3.2 of the source, in-weights learning is measured separately on the ten most common classes and on the rare classes, since the skewed training distribution makes the two different.
