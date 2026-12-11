---
type: assumption
summary: The training data is the WikiText corpus of English Wikipedia text, in its WikiText-2 or WikiText-103 version.
axis: data
source: "[[tian2023scan]]"
locator: "Section 8 and Appendix G"
review: draft
---

The training data is the **WikiText** corpus of English Wikipedia text, in its WikiText-2 or its WikiText-103 version, used for next-token prediction.

```quote
We use WikiText [25] dataset to verify our theoretical findings. This includes two datasets, WikiText2 and WikiText103. We train both on 1-layer transformer with SGD optimizer.
```

## Remarks

- The two versions differ in size: WikiText-103 is the larger corpus, and its note is [[WikiText-103]]. The source does not state the size of WikiText-2.
- The source trains one-layer and three-layer transformers on the corpus with stochastic gradient descent, and shows the attention of the first layer becoming sparse in Figure 7.