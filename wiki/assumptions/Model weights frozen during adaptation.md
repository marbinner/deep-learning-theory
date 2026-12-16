---
type: assumption
summary: "Every weight of the pretrained model stays fixed while adaptation happens; only the added prompt parameters receive gradient updates."
axis: algorithm
source: "[[lester2021power]]"
locator: "Sections 1 and 2"
review: draft
---

The adaptation of a pretrained model to a task happens with every weight of the model frozen: the only trainable parameters of the system are those of the prompt prepended to the input, and they are updated by backpropagation of the task loss.

```quote
In this paper, we propose prompt tuning as a further simplification for adapting language models. We freeze the entire pre-trained model and only allow an additional $k$ tunable tokens per downstream task to be prepended to the input text. This "soft prompt" is trained end-to-end and can condense the signal from a full labeled dataset, allowing our method to outperform few-shot prompts and close the quality gap with model tuning [...]
```

## Remarks

- The condition is on the algorithm only: what is tuned and what stays fixed. It says nothing about which model, which task, how the prompt is initialized or how long it is.
- It differs from prompted evaluation with nothing trained ([[Prompted evaluation without weight updates]]), which restricts a different part of the setup: the evaluation of an untrained model, with the task information given in a system prompt.
- The three prompting methods this wiki records under this condition differ only in where the trainable vectors enter: the input embedding layer ([[lester2021power]]), every layer of the language model, applied to GPT-2 and BART for generation tasks ([[li2021prefix]]), or every layer of a bidirectional encoder ([[liu2022ptuning]]).