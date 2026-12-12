---
type: assumption
summary: The model is evaluated by accuracy on seven few-shot language-modeling tasks, LAMBADA, HellaSwag, PIQA, WinoGrande, ARC-easy, ARC-challenge and OpenBookQA.
axis: target
source: "[[bae2025]]"
locator: "Appendix E, Evaluation setting"
review: draft
---

The target is accuracy on the seven few-shot tasks of the Language Model Evaluation Harness that the source names: LAMBADA, HellaSwag, PIQA, WinoGrande, ARC-easy, ARC-challenge and OpenBookQA, with the standard number of shots of the harness for each.

```quote
Additionally, we used the Language Model Evaluation Harness framework (Gao et al., 2023) to evaluate accuracy on seven few-shot tasks: LAMBADA (Paperno et al., 2016), HellaSwag (Zellers et al., 2019), PIQA (Bisk et al., 2020), WinoGrande (Sakaguchi et al., 2020), ARC-easy and ARC-challenge (Clark et al., 2018), and OpenBookQA (Mihaylov et al., 2018).
```

## Remarks

The condition fixes the tasks and the metric; it does not fix the model or the number of examples of each task, which are those of the harness. The source also reports perplexity on SlimPajama, RedPajama and PG19, which is not the target of this condition.
