---
type: assumption
summary: The model is pretrained on natural language, or on a mix of natural language and non-Python code, and then fine-tuned on Python source code.
axis: data
source: "[[hernandez2021scaling]]"
locator: "Section 1.1"
review: draft
---

The model is trained in two stages on two corpora: first it is pretrained on a corpus of natural language, or on an equal mix of natural language and non-Python source code, and then it is fine-tuned on a corpus of Python source code. The condition fixes the two data distributions and nothing else.

```quote
We train a series of transformer language models with a variety of sizes with 3 different dataset curricula: train from-scratch on python code, pre-train on natural language then fine-tune on python code, and pre-train on an equal mix of natural language and non-python code then fine-tune on python. We vary the size of the network and the fine-tuning dataset, and measure the performance on a held-out test set of python code.
```

## Remarks

- The source's corpora are a mix of WebText2, Common Crawl, English Wikipedia and Internet Books for the natural-language pre-training, 240 billion characters of non-Python code for the mixture, and 22 billion characters from public GitHub repositories for Python, with 3% held out for evaluation (Sections 1.1 and 2).
- The condition is about the distributions only. The size of the fine-tuning set is a condition on the regime, and the way the two stages are run is a condition on the algorithm.
