---
type: assumption
summary: The fine-tuning set is about as large as, or larger than, the amount of in-domain data that a from-scratch model of that size would want.
axis: regime
source: "[[hernandez2021scaling]]"
locator: "Section 3.2"
review: draft
---

The fine-tuning set is about as large as, or larger than, the amount of in-domain data that a model of that size would want for training from scratch. In this regime the fine-tuning data no longer limit the model, and more of it can make the converged performance worse.

```quote
However, as shown with the smallest models in Section 3.1, once we start to have as much or more data than we’d want for training from scratch, fine-tuning gets substantially worse converged performance and as such is also less compute efficient.
```

## Remarks

- The source measures the size of the fine-tuning set as a fraction of the amount of data at which a model of that size reaches 99% of the performance that infinite data would yield (a loss within 1% of the infinite-data loss), and calls the regime high-data as that fraction approaches one (Section 3.1 and Appendix A).
- The complement is the [[Low-data regime of fine-tuning]].
