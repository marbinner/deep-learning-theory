---
type: assumption
axis: algorithm
summary: The continued pretraining runs use a 256-token window, a batch size of 128 (160m) or 40 (2.8b), and a constant learning rate from the 80K checkpoint's schedule.
source: "[[huang2024demystifying]]"
locator: "Appendix B.5"
review: draft
---

The continued pretraining runs of the injection experiments use a window of 256 tokens, a batch size of 128 for the 160m models and 40 for the 2.8b models, and a learning rate held constant throughout the run at the value of the 80K checkpoint's schedule for each model family, with the optimizer state initialized by pretraining on 1M examples from the Pile (Appendix B.5).

```quote
We use a window size of $256$ tokens for all experiments reported in the paper except the single-shot experiment [...] We use a batch size of 128 examples for the 160m models and a batch of size of 40 examples for the 2.8b models. [...] For learning rate, we use the learning rate at the 80K checkpoint for each model family, namely ${2.79}\times 10^{4}$ for 160m models and ${7.46}\times 10^{5}$ for 2.8b models. [...] We keep the learning rate constant throughout the training [...] To initialize the optimizer state, we pre-train from either step 0K (i.e., 1K step before the earliest checkpoint in our experiment) or step 79K (i.e., 1K step before the latest checkpoint in our experiment) for 1M examples.
```

## Remarks

- This condition records what the source reports for the runs of [[Uniformly repeated sequences are memorized by later pretraining checkpoints]]; it says nothing about the original pretraining's schedule, which reaches those checkpoints.
- The source prints the two learning rates as `${2.79}\times 10^{4}$` (160m) and `${7.46}\times 10^{5}$` (2.8b); the exponents are copied into the quote block above as printed.