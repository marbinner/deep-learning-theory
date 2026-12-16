---
type: assumption
summary: The model answers each few-shot addition problem through the Chat Completions endpoint of the OpenAI API with greedy decoding at temperature zero, and the accuracy is computed by extracting the numbers from the response.
axis: algorithm
source: "[[singh2024tokenization]]"
locator: "Section 2.1"
review: draft
---

The [[Decimal addition task|decimal addition]] instances are answered by the model through the Chat Completions endpoint of the OpenAI API, with greedy decoding at temperature zero in all experiments: the model emits its most likely next token at every step. The accuracy is computed by extracting the numbers from the model's response.

```quote
We evaluate GPT models through the Chat Completions endpoint on the OpenAI API55 5 https://platform.openai.com/ on few-shot addition problems. [...] We use greedy decoding (temperature=0) in all experiments. Accuracy was computed by extracting numbers from model responses.
```

## Remarks

- The condition says how the answer is produced: the Chat Completions endpoint of the OpenAI API, and greedy decoding at temperature zero. It says nothing about which model, which problems, or how the digits are segmented; the results that hold under this condition vary the segmentation through the prompt ([[Numbers written with separators every three digits from the right]]).
- The response is not guaranteed to be deterministic even at temperature zero: the paper reports that it "did notice some non-determinism, even at temperature 0" when using the supposed "fixed" models, which it attributes to non-determinism in floating-point arithmetic (Appendix E.2).
- The source does not name any training procedure for the models it evaluates — they are closed models accessed through the API — so the objective, the initialization and the algorithm of their training are not recorded here, and neither is any optimizer or stopping time: the condition is about the evaluation, not the training.