---
type: assumption
summary: "The training data is a corpus of natural-language token sequences: filtered Common Crawl data and internet books, with smaller distributions including about 10% Python code."
axis: data
source: "[[olsson2022induction]]"
locator: "Model Analysis Table"
review: draft
---

The data is a corpus of natural-language token sequences: for the small models of [[olsson2022induction]], an earlier version of the dataset described in Askell et al., consisting of filtered Common Crawl data and internet books together with smaller distributions including about 10% Python code; for the full-scale models, an improved version of roughly the same distribution; and for one further series of small models, internet books only. All models trained on a given dataset saw the same examples in the same order, and no model saw the same training data twice.

```quote
The dataset used for training the small models and smeared key models was an earlier version of the dataset described in Askell et al., consisting of filtered common crawl data and internet books, along with several other smaller distributions, including approximately 10% python code. The full-scale models were trained on an improved version of roughly the same data distribution. Additionally, another set of the small models was trained on a different dataset, consisting of just internet books, to explore the impact of varying the dataset.
```

## Remarks

- The corpus fixes the input distribution; what the model is trained to predict and by which loss is the target and objective of [[autoregressive next-token prediction]] and [[autoregressive next-token objective]], which this condition is stated alongside.
- A second set of small models was trained on internet books only, to explore the impact of varying the dataset; the paper reports that the phase change develops in the same way there.
