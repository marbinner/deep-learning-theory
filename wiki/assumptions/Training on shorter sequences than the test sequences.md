---
type: assumption
summary: The model is trained on sequences no longer than a maximum training length and evaluated on sequences longer than it.
axis: regime
source: "[[kazemnejad2023impact]]"
locator: "Section 3, Length Generalization Setup"
review: draft
---

The model is trained on inputs of at most $T$ tokens and evaluated on inputs of length up to some longer maximum, so that the test distribution of input lengths puts mass beyond the longest length seen in training. Where the test set also contains lengths within the training range, the results report the lengths beyond $T$. The task and the architecture are the same at both lengths.

> [!notation]
> - $T$ — the maximum number of tokens in a training sequence.

```quote
For each task, we train on a finite number of examples of up to a certain length and test them on both seen and unseen lengths at inference. [...] Using this function and a threshold $L$, we employ samples where $\lambda\leq L$ for learning the task and samples where $\lambda>L$ for evaluating generalization.
```

## Remarks

- This is a condition on the `regime` rather than on the `data`: the distribution of the task is unchanged and only the size of the input grows, which is the size that the source varies and the one the results are about. The corpus or the task suite that stays fixed is a condition of each result on the `data`.
- The source writes the threshold as `L`; this wiki writes `L` for the depth of a network, so the threshold is translated to $T$.
- A result that holds under this condition says nothing about a model trained on the lengths it is tested on. The papers that use it vary $T$: 512, 1024 and 3072 tokens for the language-model runs of [[press2022train]], 20 tokens for the reasoning tasks of [[kazemnejad2023impact]], 40 tokens for those of [[ruoss2023randomized]], and 50 tokens for the count task of [[zhou2023what]].
