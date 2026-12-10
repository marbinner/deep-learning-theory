---
type: assumption
summary: The model is trained from scratch on the task instances by autoregressive next-token prediction, with the log-likelihood of the answer as the objective.
axis: objective
source: "[[kazemnejad2023impact]]"
locator: "Section 3, Architecture"
review: draft
---

The model is trained from scratch on the training instances of one task, by autoregressive next-token prediction: the objective is the log-likelihood of the answer tokens given the instance tokens and the answer tokens before them. There is no separate task-specific head and no fine-tuning of a pretrained model.

```quote
Given the absence of publicly available Transformer-based LM trained with aforementioned PEs on the same pretraining data, we opt to train our models from scratch for each task on its training data with the autoregressive language modeling objective $\log p_{\theta}({\bm{y}}|{\bm{x}})=\sum_{t=1}^{T}\log p_{\theta}(y_{t}|{\bm{x}},{\bm{y}}_{1:t-1})$.
```

## Remarks

- This is the objective of the reasoning experiments of [[kazemnejad2023impact]] and [[zhou2023what]], which both train from scratch on one task. It differs from [[autoregressive next-token objective]], which is the objective of pretraining on a corpus of natural text.
- The loss is the negative log-likelihood, which is the [[cross-entropy loss]] of the next token; the source writes the objective as a log-likelihood and does not name the loss.
