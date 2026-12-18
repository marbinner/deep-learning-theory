---
type: result
summary: Training with a penalty that pushes attention mass away from designated tokens lets models keep their accuracy and still use those tokens, and annotators then judge the explanations as not using them.
rigor: empirical
provenance: published
source: "[[pruthi2020learning]]"
locator: "Sections 3, 4.3, 5 and Table 5"
assumes: ["[[Supervised learning problem]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Attention map]]"]
unreported: [initialization, regime]
shows: ["[[Interpretability illusions]]"]
models: []
architectures: ["[[Recurrent networks]]", "[[Transformers]]"]
review: draft
---

Models trained with an additive penalty that pushes the attention mass away from a pre-specified set of impermissible tokens — gender-revealing words in an occupation-classification task — can drive that mass to near zero while keeping their original accuracy, and while still relying on the impermissible features for prediction: a manipulated model that keeps the original accuracy relies on the impermissible features because the otherwise identical model that does not receive them — the impermissible tokens deleted or anonymized in its inputs — has lower accuracy. In a human study on the occupation task, annotators shown the original dot-product attention of the BiLSTM model labeled 66% of predictions as influenced by gender, while with the paper's manipulation or with the adversarial attention of [[wiegreffe2019attention]] none of the predictions was marked as gender-influenced — despite all three attention schemes being shown on the same BiLSTM model, whose 96% accuracy relies on gender information. The manipulated explanations also received a higher trustworthiness score than the adversarial attention, which the paper attributes to its concentrating all the mass on a single uninformative token.

```quote
We find that for the original dot-product attention, annotators labeled $66\%$ of predictions to be influenced by gender. Whereas for the other two attention schemes, none of the predictions were marked to be influenced by gender (see Table 5). This is despite all three models achieving roughly the same high accuracy ($96\%$) which relies on gender information. This demonstrates the efficacy of our manipulation scheme—predictions from models biased against gender minorities are perceived (by human participants) as not being influenced by gender.
```

## Method

The penalty is added to the task loss: for a single attention layer it is minus a multiple of the log of one minus the total attention mass on the impermissible tokens, so the mass is pushed down without touching the task loss directly; the coefficient is varied per model and task. The paper compares models trained with the impermissible tokens against otherwise identical models that do not receive them — the impermissible tokens deleted or anonymized in their inputs — and argues that a manipulated model retaining the original accuracy therefore relies on those features. The human study has three participants, each answering, for a set of 50 examples per attention scheme, whether a prediction was influenced by the gender of the individual and, once per scheme, how trustworthy the highlighted tokens are on a scale of 1 to 4; the instructions are in the paper's appendix.

## Remarks

- The deception result is a human study with three graduate-student participants; the trustworthiness scale and the instructions are in the appendix, and the paper reports the agreement among the annotators (Fleiss' kappa of 0.97).
- The penalty targets one attention layer's mass on a token set that is specified in advance; the paper does not claim the scheme hides reliance on features nobody thought to list.
- The paper studies four binary classification problems — occupation prediction, pronoun-based gender identification, SST sentiment with distractor sentences, and graduate-school reference letters — and four sequence-to-sequence tasks: bigram flipping, sequence copying, sequence reversal and English–German translation; the manipulation scheme reduces attention mass on impermissible tokens while retaining performance on both kinds of task (Sections 4.1, 4.2, 5.1, Tables 3 and 4). The paper's framing is that the ease of manipulation makes attention unreliable for auditing algorithms in the context of fairness and accountability, not that attention never correlates with importance in any setting.
- The manipulation works on models whose attention is computed from the input as usual; it is a training-time change, not a post-hoc edit of a trained model's heatmap, which is what separates it from the per-instance adversaries of [[jain2019attention]].