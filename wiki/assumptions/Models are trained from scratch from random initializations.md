---
type: assumption
summary: The models are initialized from random draws and trained from scratch on the task data, with no pretrained checkpoint.
axis: initialization
source: "[[salvatore2025lost]]"
locator: "Section 2.2"
review: draft
---

The models are initialized from random draws and trained from scratch on the task data, with no pretraining on natural text and no pretrained checkpoint as the starting point. The source trains GPT-2 Small, GPT-2 Large, LLama-3.2-1B, an RNN-based seq2seq model and a T5 encoder–decoder in this way, on 100,000 randomly sampled sequences for 25 epochs.

```quote
We train GPT-2 Small, GPT-2 Large, and LLama 3.2-1B on each of the described memory tasks, using randomly shuffled target sequences to encourage order-agnostic recall. [...] For all tasks, we use sequence lengths of 64 items, i.e., randomly sampled nouns in the memory tasks and randomly sampled single symbols (e.g., ’#’, ’G’, ’9’, etc.) in the masked sequence completion tasks, and train all models from random initializations on 100,000 randomly sampled sequences for 25 epochs.
```

## Remarks

The source does not report which random initialization scheme or optimizer was used, nor the loss function by name; those parts of the setup are left out of the results of this change. This condition rules out the pretrained language models of [[liu2024lost]] and [[hsieh2024found]], whose positional bias is observed at inference time.
