---
type: assumption
summary: "The multi-agent debate experiment is evaluated only on the complete GSM8K test set, not on CommonSenseQA or HotpotQA."
axis: data
source: "[[huang2023correct]]"
locator: "Section 4"
review: draft
---

The multi-agent debate experiment is evaluated on GSM8K only, using the complete test set of 1,319 grade-school mathematics problems. It does not evaluate CommonSenseQA or HotpotQA, and it uses the complete GSM8K test set rather than the 100 examples used by Du et al.

```quote
We adopt their method to test performance on GSM8K. For an unbiased implementation, we use the exact same prompt as Du et al. (2023) and replicate their experiment with the gpt-3.5-turbo-0301 model, incorporating 3 agents and 2 rounds of debate.
The only distinction is that, to reduce result variance, we test on the complete test set of GSM8K, compared to their usage of 100 examples.
```
