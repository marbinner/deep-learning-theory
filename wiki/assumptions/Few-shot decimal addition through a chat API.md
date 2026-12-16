---
type: assumption
summary: The decimal addition instances are posed to a frontier chat model through its chat API as few-shot problems with 7- to 9-digit operands and greedy decoding, and the answer is scored by exact match after extraction from the response.
axis: data
source: "[[singh2024tokenization]]"
locator: "Section 2.1"
review: draft
---

The [[Decimal addition task|decimal addition]] instances are posed to a frontier chat model through its chat API as few-shot problems: the operands have 7 to 9 digits, the demonstrations in the prompt have the same form as the query problem (digit lengths and tokenization direction), the model's weights are not updated, decoding is greedy, and the accuracy is computed by extracting the numbers from the model's response.

```quote
We evaluate GPT models through the Chat Completions endpoint on the OpenAI API55 5 https://platform.openai.com/ on few-shot addition problems. [...] For shots, we consider 1-, 2-, 4-, and 8-shots. Shots are sampled randomly for each ‘‘query’’ problem, and are provided to the model as a multi-turn dialogue. [...] We use greedy decoding (temperature=0) in all experiments. Accuracy was computed by extracting numbers from model responses.
```

## Remarks

- The condition fixes how the instances reach the model: a chat API, few-shot demonstrations whose form matches the query, greedy decoding, and scoring by extracting the answer from the response. It says nothing about which model, which tokenizer, or which segmentation of the digits; those are varied by the results that use this condition.
- The model's weights are not updated at any point: the model is evaluated as it is, which is the writer's reading of the setup (a chat endpoint, no fine-tuning mentioned anywhere in the paper), not something the paper states outright.
- The digit-length control (7 to 9 digits, each addend 3 tokens under the OpenAI tokenizer) is part of the condition as the source states it: it is what makes the addends segment into whole tokens under the tokenizer the paper studies.