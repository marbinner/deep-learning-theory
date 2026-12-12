---
type: assumption
summary: The fine-tuning set is at most 10% of the amount of in-domain data at which a model of that size reaches 99% of the performance that infinite data would yield, that is, a loss within 1% of its infinite-data loss.
axis: regime
source: "[[hernandez2021scaling]]"
locator: "Section 1.1 and Appendix A"
review: draft
---

The fine-tuning set is small compared with the amount of in-domain data that the model could use: it is at most 10% of the amount at which a model of that size reaches 99% of the performance that infinite in-domain data would yield, that is, a loss within 1% of its infinite-data loss. The condition fixes the proportion between the two sizes, and so the regime in which the fine-tuning data, and not the model's capacity, limit the loss.

```quote
We define the low-data regime as having 10% or less of the amount of data it would take to get to 99% of the performance that infinite data would yield.
```

## Remarks

- The source estimates the amount of data at which a model reaches 99% of the performance that infinite data would yield, that is, a loss within 1% of its infinite-data loss, by intersecting the learning curves of the same model on fractions of the dataset, with 99% for the from-scratch models and 95% for the fine-tuned ones (Appendix A). The difference is a judgment call of the source.
- The source also uses the complement, the high-data regime, in which the fine-tuning set approaches or exceeds that amount (Section 3.1).
