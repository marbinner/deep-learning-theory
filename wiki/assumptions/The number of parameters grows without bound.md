---
type: assumption
summary: The number of parameters of the random field, which is the dimension of the space it is defined on, grows without bound while the covariance profile is held fixed.
axis: regime
source: "[[bray2007statistics]]"
locator: "The paragraph after Eq. (1)"
review: draft
---

The number of parameters $p$ of the random field, which is the dimension of the Euclidean space on which it is defined, grows without bound, while the covariance profile $c$ of [[Gaussian random field with a translation-invariant covariance]] is held fixed. Every statement about the limit is a statement about this regime, and it says nothing about a fixed dimension or about the rate of convergence.

```quote
This scaling in $N$ ensures the existence of the thermodynamic limit (as $N\to\infty$) of what is known as the toy model, whose statics [7] and dynamics [8] have been studied in the literature.
```

## Remarks

- The source writes the dimension `N`; this wiki writes it $p$, the number of parameters, because the coordinates of the field are the parameters of the model the field stands for.
- The condition is one of the regime and not of the field itself: it says which size is large, and leaves the covariance, the data, the target, the algorithm and the initialization untouched.
