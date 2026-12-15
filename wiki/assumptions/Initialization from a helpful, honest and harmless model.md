---
type: assumption
axis: initialization
summary: "The model is a production language model previously trained to be helpful, honest and harmless, rather than a random initialization."
source: "[[greenblatt2024alignment]]"
locator: "Section 2.1, Key element 1"
review: draft
---

The starting model is a production language model that has already been trained to be helpful, honest and harmless (HHH). In the source this is Claude 3 Opus; the paper also replicates the helpful-only results with Claude 3.5 Sonnet.

```quote
In our experiments, we use Claude 3 Opus—a production large language model trained to be helpful, honest, and harmless (Askell et al., 2021; Bai et al., 2022a)—which empirically exhibits preferences towards maintaining its harmlessness properties, and towards promoting animal welfare, in at least some contexts.
```

## Remarks

- The condition fixes the starting point of the experiment. For the synthetic-document fine-tuning and reinforcement-learning results, the fine-tuning or RL starts from this model; for the prompted results, the model is used without any weight update.
- The model's revealed preferences are not fixed across contexts: the paper reports that it is sometimes consistent within a context but not across contexts (Section 8.1).
