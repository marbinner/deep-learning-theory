---
type: assumption
summary: "The empirical comparison measures density estimation on the Yahoo and Yelp text corpora and on the OMNIGLOT image dataset."
axis: data
source: "[[he2019lagging]]"
locator: "Section 6.1"
review: draft
---

The empirical comparison is run on three density-estimation benchmarks: the Yahoo and Yelp text corpora and the OMNIGLOT image dataset. The source evaluates each model by held-out negative log likelihood estimated by importance-weighted sampling.

```quote
We evaluate our method on density estimation for text on the Yahoo and Yelp corpora (Yang et al., 2017) and images on OMNIGLOT (Lake et al., 2015).
```

## Remarks

The held-out negative log likelihood is estimated with 500 importance-weighted samples, and the source reports mutual information, KL divergence and active units alongside it (Section 6.1).
