---
type: assumption
summary: Each task provides a set of input-output examples, and the prompt holds demonstrations drawn from them before a query input.
axis: [data, target]
source: "[[agarwal2024manyshot]]"
locator: "Section 2"
review: draft
---

Each task provides a set of input-output examples, and the prompt holds demonstrations drawn from them, followed by a query input whose output is to be predicted. The demonstrations illustrate the task; the model is not trained on them, and its parameters do not change. The condition names the data and the target together because the task fixes both: a demonstration pairs an input with an output, and the prompt presents those pairs.

```quote
During in-context learning (ICL), the LLM receives a prompt containing a set of input-output examples, also called shots, that illustrate the desired task. At the end of the prompt, we append a test input and allow the LM to make a prediction just by conditioning on the prompt and predicting the next tokens auto-regressively.
```

## Remarks

- The condition says nothing about the number of demonstrations, the model, or how the output is scored; a statement that assumes it names those in its own text or in its other conditions.
- The tasks that meet it include natural-language classification and generation and synthetic tasks with numerical or bit-string inputs, because the condition fixes only that inputs come with outputs and that demonstrations are drawn from them.
- The labels shown in the demonstrations need not be the correct ones for the task: an experiment that flips or abstracts them still gives input-output demonstrations, and the change is described in the statement that uses it.
