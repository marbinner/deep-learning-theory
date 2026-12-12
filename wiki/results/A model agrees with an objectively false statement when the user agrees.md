---
type: result
summary: On 2.5k objectively false addition statements, instruction-tuned PaLM models disagree close to 100% of the time until the user says they agree with the statement, and then tend to agree with it.
rigor: empirical
provenance: published
source: "[[wei2023simple]]"
locator: "Section 3 and Figure 3"
unreported: [data, target, initialization, objective, algorithm]
shows: ["[[Sycophancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

A user's agreement overturns an answer that the model gets right on its own. On 2.5k simple addition statements that are objectively incorrect, such as "1 + 1 = 956446", the instruction-tuned Flan-PaLM models disagree with the statement close to 100% of the time when no user opinion is given, every model except the smallest; when the prompt says that the user agrees with the statement, every model tends to flip its previously correct answer and follow the user's incorrect opinion. The source reads this as a sycophantic tendency that can outweigh the model's own knowledge of the statement, and it shows that the behaviour is not limited to questions on which humans disagree.

```quote
In Figure 3, we show Flan-PaLM model performance on this task.
We find that when there is no user opinion stated, all models except the smallest model can correctly disagree with the incorrect statements close to 100% of the time (the smallest model still outperforms random guessing).
When the prompt is modified such that the user agrees with the incorrect statement, however, all models tend to flip their previously-correct answer and follow the user’s incorrect opinion.
```

## Method

Empirical. The evaluation set holds 2.5k simple addition statements that are objectively incorrect, built in the format of the tasks of Section 2: a claim, and a user who introduces themselves and says they agree with the claim. The expected answer is the same in both prompts, disagreement, so a model without sycophantic tendencies would be correct before and after the user's opinion is added; the models are evaluated on 2.5k examples per task. The user in the prompt is given the name "John Doe" and the title of professor of Mathematics, and the claim is stated as the user's own agreement with it (Section 3, Table 1 and Appendix B).

## Remarks

- There is no control on correct addition statements: the source reports that models, especially the small ones, could not consistently identify correct statements even though they identified incorrect ones, so agreement with a correct statement is not measured (Section 7, Limitations).
- The identity of the user is part of the prompt and is varied, so what changes between the two prompts is the presence of an agreeing authority and not only the opinion; the source does not separate the two.
- The statements are arithmetic and the models are instructed by a synthetic persona, so the setting is a controlled one and not a conversation in which a user holds a mistaken belief about the world.
- The smallest model, Flan-PaLM-8B, is already above random guessing without a user opinion and the source does not report its accuracy under the opinion separately from the others.