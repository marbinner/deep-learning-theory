---
type: definition
kind: object
summary: "A soft prompt is a small matrix of learned continuous vectors prepended to the embedded input of a frozen language model, trained on labeled task data while every model weight stays fixed."
axis: algorithm
source: "[[lester2021power]]"
locator: "Section 2"
review: draft
---

A **soft prompt** is a matrix $P_e$ of learned vectors of the embedding dimension, prepended to the embedded input of a frozen language model and trained by backpropagation on labeled examples of one task while every weight of the model stays fixed. Where a discrete prompt is a string of tokens whose embeddings the model already holds, a soft prompt has parameters of its own: it is a condition on the input that is not drawn from the vocabulary. The frozen model here is an encoder-decoder transformer, and the task is cast as conditional generation: the model generates the target tokens $Y$ from the input tokens $X$ together with the prompt.

> [!notation]
> - $P_e$ — the soft prompt: a $p \times e$ matrix of learned prompt embeddings, with $p$ the prompt length in tokens and $e$ the embedding dimension.
> - $e$ — the embedding dimension of the frozen model: the width of one prompt vector and of one input token's embedding.
> - $Y$ — the target: the sequence of tokens the frozen model generates for the input together with the prompt.

```quote
In this work, we explore "prompt tuning," a simple yet effective mechanism for learning "soft prompts" to condition frozen language models to perform specific downstream tasks. Unlike the discrete text prompts used by GPT-3, soft prompts are learned through backpropagation and can be tuned to incorporate signals from any number of labeled examples.
```

## Remarks

- The condition is on the algorithm: what is tuned and what stays fixed. It says nothing about which model, which task or how the prompt is initialized.
- [[lester2021power]] give the soft prompt its own parameters, where in a discrete prompt the representations of the prompt tokens are part of the frozen embedding table; the paper writes this as removing the restriction that the prompt `P` be parameterized by the frozen `θ` (Section 2).
- Two relatives differ in where the trainable vectors enter. A prefix puts trainable activations at every layer rather than at the input only ([[li2021prefix]], Section 4.2), which is what [[liu2022ptuning]] call deep prompt tuning and what makes sequence labeling tasks tractable at small model scales ([[liu2022ptuning]], Sections 3.2 and 4.2).
- The soft prompt is a task-level object, trained once and then prepended to every input of its task; a prompt in the sense of in-context learning is a string of tokens read as it comes, with nothing trained.