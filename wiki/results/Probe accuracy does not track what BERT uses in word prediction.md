---
type: result
summary: "On BERT-base, high linear-probe accuracy on six linguistic properties does not track what removing the property does to word prediction: removing dependency information costs 87.0 points, removing phrase-boundary information none."
rigor: empirical
provenance: published
source: "[[elazar2021amnesic]]"
locator: "Section 4 and Table 1"
assumes: ["[[Masked language modeling]]", "[[Iterative nullspace projection]]"]
quantity: ["[[Amnesic effect of a property]]"]
architectures: ["[[Transformers]]"]
about: ["[[Probing]]"]
unreported: [initialization]
review: draft
---

On BERT-base-uncased, a linear probe recovers all six studied properties of English text above the majority rate: dependency labels at $76.00$ accuracy, fine-grained part-of-speech at $89.50$, coarse part-of-speech at $92.34$, named-entity labels at $93.53$, and phrase start and phrase end at $85.12$ and $83.09$. The [[Amnesic effect of a property|amnesic effect]] of the six properties differs widely. Removing dependency information from the representation lowers word-prediction accuracy by $87.0$ points, fine-grained part-of-speech by $81.8$, coarse part-of-speech by $32.2$ and named-entity information by $10.8$, while removing phrase-start and phrase-end information raises it by $0.21$ and $0.32$ points. The paper reports that probe accuracy and the amnesic effect are not correlated ($p = 0.871$), so a high probe accuracy on a property does not show that the model uses the property in word prediction.

```quote
Probing achieves substantially higher performance over majority across all tasks. Moreover, after neutralizing the studied property from the representation, the performance on that task drops to majority [...] Next, we compare the LM performance before and after the projection and observe a major drop for dep and f-pos information (decrease of 87.0 and 81.8 accuracy points respectively), and a moderate drop for c-pos and ner information (decrease of 32.2 and 10.8 accuracy points respectively). [...] Interestingly, for phrase start and phrase end we observe a small improvement in accuracy of 0.21 and 0.32 points respectively. [...] Finally, the probe accuracy does not correlate with task importance as measured by our method (Spearman correlation of 8.5, with a p-value of 0.871).
```

## Method

The representation is that of BERT-base-uncased, a transformer encoder with 12 layers, for a token in its context. The property is removed by iterative nullspace projection: linear support-vector classifiers are trained to predict the property from the representations of 100,000 tokens, and the directions they use are projected out one after another until no classifier does better than one point above majority on the development set. The word-prediction accuracy and the Kullback–Leibler divergence between the output distributions before and after the removal are measured, and compared with the same number of random directions removed. The properties are coarse and fine-grained part-of-speech and dependency labels from the English Universal Dependencies treebank, and named entities and phrase boundaries from English OntoNotes. The probe accuracy in the first sentence is the accuracy of the linear probe before any removal.

## Remarks

The paper reports that the same analysis on the non-masked input, and on the masked input of Section 5, gives different numbers; the finding here is the one of Section 4, on the model's representations of tokens in their ordinary context.

The comparison across properties is limited: the number of directions removed differs between properties, and the paper says this prevents ranking them by importance. The removal is linear only, and restoring the removed property to the representation recovers the original accuracy in most but not all cases, so some unrelated information is removed with the property.

The source reports the Spearman correlation as `8.5`, which is outside the range of a correlation coefficient; the p-value is $0.871$. The note repeats the paper's conclusion that the two are not correlated and does not use the coefficient itself.