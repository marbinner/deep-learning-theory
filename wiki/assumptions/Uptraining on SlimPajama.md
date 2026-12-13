---
type: assumption
summary: The model is uptrained on the SlimPajama dataset for 15 or 60 billion tokens.
axis: data
source: "[[bae2025]]"
locator: "Appendix E, Uptraining setting"
review: draft
---

The model is uptrained on 15 or 60 billion tokens of the [[SlimPajama]] dataset, a cleaned and deduplicated version of RedPajama whose source data primarily consists of web-crawled data, along with data from GitHub, books, arXiv, Wikipedia and StackExchange.

```quote
To convert vanilla Transformers into Recursive Transformers, we conducted further uptraining on either 15 billion or 60 billion tokens from the SlimPajama dataset (Soboleva et al., 2023). SlimPajama is an open-source dataset designed for training large language models, which is created by cleaning and deduplicating the RedPajama dataset (Computer, 2023). The source data primarily consists of web-crawled data, along with data from Github, books, Arxiv, Wikipedia, and StackExchange.
```

## Remarks

The condition fixes the corpus and the two uptraining lengths; it does not fix the number of loops, the initialization or the optimizer, which are conditions of their own.
