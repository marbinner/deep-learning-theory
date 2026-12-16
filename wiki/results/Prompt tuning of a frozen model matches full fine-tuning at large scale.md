---
type: result
summary: "Tuned soft prompts on a frozen T5-XXL match full model tuning on SuperGLUE, with over 20,000 times fewer task-specific parameters; below about ten billion parameters they fall short."
rigor: empirical
provenance: published
source: "[[lester2021power]]"
locator: "Section 3.1, Figure 1"
assumes: ["[[Soft prompt]]", "[[Model weights frozen during adaptation]]"]
unreported: [data, target, objective]
shows: []
about: ["[[Expressivity of prompting]]"]
architectures: ["[[Transformers]]"]
review: draft
---

With a [[soft prompt]] of $p = 100$ tokens trained on the labeled examples of one task, and every weight of a frozen T5.1.1 checkpoint held fixed, the tuned prompt reaches the performance of full model tuning on SuperGLUE once the frozen model has 11 billion parameters: at that size prompt tuning matches even the stronger multi-task model-tuning baseline, with over 20,000 times fewer task-specific parameters (Section 3.1, Figure 1). At every smaller size tested — Small, Base, Large, XL — prompt tuning falls short of model tuning, and the gap between the two narrows as the model grows (Figure 1). Prompt tuning also beats the manually written few-shot prompts of GPT-3 by a wide margin: prompt-tuned T5-Large beats the 175-billion-parameter GPT-3, which is over 220 times larger (Section 3.1).

```quote
In Figure 1 (p. 1), we see that prompt tuning becomes more competitive with model tuning as scale increases. At the XXL size (11 billion parameters), prompt tuning matches even the stronger multi-task model tuning baseline, despite having over $20{,}000$ times fewer task-specific parameters.
```

## Method

Every number is a measurement on public T5.1.1 checkpoints of five sizes, from Small to XXL (11 billion parameters), trained and evaluated on the eight SuperGLUE tasks, with three runs per configuration ([[lester2021power]], Sections 3 and 3.1). The prompts are trained for 30,000 steps with T5's cross-entropy loss, a constant learning rate of 0.3, batch size 32 and the Adafactor optimizer, with early stopping on each task's development metric; the default configuration uses an LM-adapted checkpoint, class-label initialization and a prompt length of 100 tokens (Section 3). The model-tuning baseline is the T5 library's own default hyperparameters, tuned per task, and the stronger baseline is T5's multi-task tuning setup (Section 3.1). The GPT-3 numbers are those reported by Brown et al. (2020), not re-measured.

## Remarks

- The result is about task performance on eight English language understanding benchmarks with one family of frozen encoder-decoder models. It says nothing about what a prompt can express, and no theorem is involved.
- The comparison across model sizes is one architecture family over a factor of about a thousand in parameters; the source states the trend, not a law.
- The paper's own ablations bound what the finding depends on: for most sizes the prompt length matters and gains beyond 20 tokens are marginal, the XXL model works even with a single-token prompt, and going past 100 tokens is mildly detrimental for larger models; the best initialization matters less as size grows; and LM adaptation of a span-corruption checkpoint helps at every size but matters least at XXL (Section 3.2, Figure 3).
- The related finding of [[liu2022ptuning]] is that with prompts at every layer, deep prompt tuning matches fine-tuning from 335M parameters upward, on the same benchmarks; the paper attributes the input-layer shortfall to the limited number of tunable parameters and the indirect impact of the input embeddings (Section 3.2).
