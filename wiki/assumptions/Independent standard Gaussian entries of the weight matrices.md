---
type: assumption
summary: Every entry of every weight matrix is drawn independently from the standard Gaussian distribution, with no scaling by the width.
axis: initialization
source: "[[daneshmand2020batch]]"
locator: "Definition 1 and Lemma 3(a)"
review: draft
---

At initialization, the entries of every weight matrix $W^{(l)}$ are independent draws from the standard Gaussian distribution, of mean zero and variance one. Any scaling of the layers is carried by the architecture, not by the variance of the entries.

```quote
The elements of weight matrices $W_{\ell}$ are [...] samples from a distribution ${\mathcal{P}}$ that has zero-mean, unit-variance, and its density is symmetric
```

## Remarks

The source's Definition 1 allows any symmetric distribution of mean zero and variance one. Its Lemma 3 proves the collapse of the rank for the standard Gaussian in full, and for the uniform distribution on `[−√3, √3]` along a subsequence of depths only.
