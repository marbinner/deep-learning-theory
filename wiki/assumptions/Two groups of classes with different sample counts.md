---
type: assumption
summary: Each majority class has the same number of training examples, and each minority class has the same smaller number.
axis: [data, target]
source: "[[hong2024neural]]"
locator: "Theorem 3 and Section 5.3 in JMLR (Theorem 3.2 on arXiv)"
review: draft
---

The training set has two groups of class labels. Each of $K_{\mathrm A}$ majority classes contains $n_{\mathrm A}$ examples and each of $K_{\mathrm B}$ minority classes contains $n_{\mathrm B}$ examples, with $n_{\mathrm A}>n_{\mathrm B}>0$ and at least two classes in each group. Thus the sample size is $n=K_{\mathrm A}n_{\mathrm A}+K_{\mathrm B}n_{\mathrm B}$. The imbalance ratio $\rho=n_{\mathrm A}/n_{\mathrm B}$ compares examples per class, regardless of how many classes belong to each group.

```quote
[...] the dataset contains $k_{A}$ classes with $n_{A}$ points in each class and $k_{B}$ classes with $n_{B}$ points.
```

> [!notation]
> - $K_{\mathrm A}$ — number of majority classes.
> - $K_{\mathrm B}$ — number of minority classes.
> - $n_{\mathrm A}$ — examples per majority class.
> - $n_{\mathrm B}$ — examples per minority class.
> - $\rho$ — ratio of the two class sizes.

## Remarks

The two counts specify how the training labels are distributed. They impose no restriction on the frequencies at test time.
