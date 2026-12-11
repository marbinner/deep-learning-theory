---
type: definition
kind: property
summary: A pruning algorithm is consistent when the average loss on its coreset converges to the risk on the full data distribution as the number of examples grows.
source: "[[ayed2023data]]"
locator: "Definition 3"
review: draft
---

A pruning algorithm is **consistent** at a [[Data pruning algorithm|compression level]] $r$ if, for every model, the average loss on the coreset converges to the model's risk on the full data distribution as the number of examples grows. It is consistent if it is consistent at every compression level.

```quote
We say that a pruning algorithm $\mathcal{A}$ is consistent at compression level $r\in(0,1]$ if and only if it satisfies

$$\forall w\in\mathcal{W}_{\theta},\,\,\mathcal{L}_{n}^{\mathcal{A},r}(w)\rightarrow\mathbb{E}_{\mu}[\ell(y_{out}(x,w),y)]=\mathcal{L}(w)\ a.s.$$

We say that $\mathcal{A}$ is consistent if it is consistent at any compression level $r\in(0,1].$
```

## Remarks

- Consistency is about the coreset, not about the model that training finds: it says that the loss on the coreset is a faithful estimate of the loss on the data, at every choice of parameters.
- [[sorscher2022beyond]] does not use the term. Its theory instead compares the test error of the model trained on the pruned data with that of the same model trained on the full data.
