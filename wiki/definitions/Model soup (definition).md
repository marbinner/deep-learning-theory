---
type: definition
kind: procedure
aliases: [Model soups]
summary: Averaging the weights of several models fine-tuned from one initialization, uniformly or by adding models only while the average's validation accuracy does not fall.
source: "[[wortsman2022model]]"
locator: "Section 2, Recipe 1"
about: ["[[Task arithmetic and model merging]]"]
review: draft
---

A **model soup** is the average of the weights of several models that were [[Fine-tuning (definition)|fine-tuned]] independently from the same initialization, each with its own hyperparameters. The uniform soup averages all of them; the greedy soup adds models one at a time, in decreasing order of validation accuracy, keeping a model in the average only while the average's validation accuracy does not fall.

```quote
While the most straightforward approach to making a model soup is to average all the weights uniformly, we find that greedy soups, where models are sequentially added to the soup if they improve accuracy on held-out data, outperforms uniform averaging. [...] sort the models in decreasing order of validation set accuracy, and so the greedy soup can be
```

## Remarks

- The soup averages weights, not task vectors, and every model it averages shares the initialization; averaging independently trained models is a different question.
- [[yadav2024ties]] merges [[Task vector|task vectors]] and then adds the result to the initialization, which with the right weights is a weighted average of the models' weights; [[zhou2025vectors]] show the one-epoch case coincides with a single scaled step of [[Gradient descent (definition)|gradient descent]] on the summed task losses.