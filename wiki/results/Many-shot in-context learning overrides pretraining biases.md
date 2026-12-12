---
type: result
summary: With rotated or abstract sentiment labels in the demonstrations, accuracy is far below the default-label accuracy at few shots and rises with the number of demonstrations until it approaches the default-label accuracy.
rigor: empirical
provenance: published
source: "[[agarwal2024manyshot]]"
locator: "Section 4.1 and Figure 10"
about: ["[[Many-shot in-context learning]]", "[[In-context learning]]"]
assumes: ["[[Sentiment classification with labels that contradict pretraining]]", "[[Many-shot in-context learning (definition)]]", "[[Causal language modeling on natural text]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On three-way sentiment classification of financial news sentences, with the labels shown in the demonstrations rotated or replaced by abstract labels, test accuracy with a few demonstrations is much lower than with the default labels. As the number of demonstrations increases, accuracy on the rotated and abstract labels improves dramatically and approaches the accuracy of the default labels. The confidence of the model in its predicted labels changes with the number of demonstrations: for the flipped labels it first drops and then rises sharply before reaching a plateau, while for the default labels it rises steadily. The paper reads this as the many-shot prompt overcoming a bias the model learned in pretraining.

```quote
With few shots, test accuracy with replacement labels is much lower than with default labels. This suggests that with few-shot ICL, the model struggles to overcome its pre-existing biases from pre-training. However, as the number of shots increases, performance on flipped and abstract labels dramatically improves, approaching that of default labels. For default labels, confidence in predicted labels steadily increases with more shots, as shown in Figure 10 (right). In contrast, for flipped labels, confidence initially drops then sharply increases before reaching a plateau, suggesting a period of overcoming pre-training bias.
```

## Method

Empirical. [[agarwal2024manyshot]] use the Financial PhraseBank sentiment dataset and Gemini 1.5 Pro. The demonstrations are sampled from the validation set with their labels replaced, either by rotating the three default labels or by using the abstract labels A, B and C; the evaluation inputs keep their true sentiment labels. The number of demonstrations is varied from a few upwards, and Figure 10 reports test accuracy and the conditional probability of the predicted label. The paper does not state the largest number of demonstrations in the text, and the figure is the source of the curve.

## Remarks

- The result is an observation on one model and one dataset. The paper reports it as evidence that many-shot ICL can override pretraining biases, not as a general claim that every bias is overridden.
- The initial drop in accuracy and confidence at few shots is interpreted by the paper as the "early ascent" phenomenon: a small number of demonstrations may retrieve an incorrect skill, which diminishes as the number grows. That interpretation is the paper's, not a measurement of the mechanism.
- The abstract labels remove any sentiment association, while the rotated labels conflict with the association. The statement covers both replacements, as the paper does.
