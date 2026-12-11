---
type: definition
kind: procedure
axis: algorithm
summary: Comparing the representations or the outputs of two models, such as a base model and its fine-tuned version, to surface what the second model changed.
uses: ["[[Crosscoder]]"]
source: "[[Lindsey et al. 2024]]"
locator: "Section 4, Model Diffing"
review: draft
---

**Model diffing** is the procedure of comparing two models — typically a model and a version of itself, such as a base model and its finetuned version — to surface the changes between them: the features, behaviours or representations that one model has and the other does not. The source motivates it as a safety-auditing strategy: just as software is reviewed as an incremental diff, the safety of a model might be reviewed by focusing on how it has changed from a previously deployed model. A crosscoder is one tool for it: the source lists it among the applications of a crosscoder as producing shared sets of features across models, which includes one model across training or finetuning and completely independent models with different architectures.

The procedure is not limited to a model and its finetuned version. The source lists training snapshots, different training runs, dataset changes, scale, architectural changes, adversarial training and equivariance as pairs it could compare, and feature-set comparison, circuit comparison and differences in feature geometry as the questions a cross-model feature set answers.

```quote
Model Diffing – Crosscoders can produce shared sets of features across models. This includes one model across training or finetuning, and also completely independent models with different architectures.
```

## Remarks

- The source describes the problem and one method for it, and says that more work is needed to determine the conditions under which the crosscoder and the base-model-SAE descriptions of a diff are the natural ones, or whether they can be combined (Section 4.3). [[Kempf et al. 2026]] proposes criteria of its own, for the API-only setting.
- What a cross-model feature set answers is not only which features differ: the source also names circuit comparison, since shared features may perform different downstream functions in different models, and differences in feature geometry, including whether feature directions drift between the two models (Section 4.2).
- The article this definition belongs to is [[Model diffing]]; this note is the definition the article states.
- The source dates the problem to the OpenAI Clarity Team in 2018 and names later work that posed a similar problem (Section 4.1).