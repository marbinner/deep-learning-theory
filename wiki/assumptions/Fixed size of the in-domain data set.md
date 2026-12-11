---
type: assumption
summary: The number of parameters varies while the size of the in-domain data set is held fixed.
axis: regime
source: "[[hernandez2021scaling]]"
locator: "Figure 3 and Section 1.1"
review: draft
---

The number of parameters varies while the size of the in-domain data set is held fixed. The condition fixes which size is varied, so a result under it is about how the loss changes with the number of parameters at one amount of in-domain data.

```quote
When data is limiting performance, the pre-trained models have a better scaling law, in that the slope is less than zero: Figure 3 shows that as we increase model size with a fixed amount $D_{F}$ of python data to finetune on, models trained from scratch hit a wall while models that were pre-trained on language continue to improve.
```

## Remarks

- The source varies the in-domain data set across fractions of the amount of data at which a model reaches its infinite-data loss, and shows one curve for each fraction, for the from-scratch and the fine-tuned models alike (Figures 3 and 5).
- The condition says nothing about whether the data set is small or large; the low-data and high-data regimes are separate conditions on the same part of the setup.
