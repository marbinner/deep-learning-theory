---
type: result
summary: In long-tailed visual recognition benchmarks trained with standard cross-entropy, the average class margin and average logit decrease from the most frequent head class to the rarest tail class.
rigor: empirical
provenance: published
source: "[[wang2022margin]]"
locator: "Section 3.2, Eq. (7)"
assumes: ["[[Long-tailed training class frequencies]]"]
uses: ["[[Classwise margin distribution]]"]
unreported: [initialization]
about: ["[[Margins under class imbalance]]"]
review: draft
---

On long-tailed visual recognition benchmarks trained with standard cross-entropy, the average geometric margin $\bar d_j$ and average logit $\bar z_j$ of class $j$ are ordered by the class sample count: if $n_1>n_2>\cdots>n_c$, then

$$\bar d_1>\bar d_2>\cdots>\bar d_c,\qquad \bar z_1>\bar z_2>\cdots>\bar z_c.$$

The source reports this ordering for the margins and logits of each class after standard training, and uses it to motivate calibrating the margins of tail classes.

```quote
According to (6), data will be classified as class $t$ because $d_{j}<d_{t}$ when $\|\mathbf{W}_{j}\|=\|\mathbf{W}_{t}\|$. And our empirical observations show that head classes tend to have much larger margins and logits than tail classes:

$$\begin{split}&\bar{d}_{1}>\bar{d}_{2}>\cdots>\bar{d}_{K},\\
&\bar{\eta}_{1}>\bar{\eta}_{2}>\cdots>\bar{\eta}_{K},\\
&\text{if}\quad n_{1}>n_{2}>\cdots>n_{K},\end{split}$$

(7)

where $\bar{d}_{j}$ and $\bar{\eta}_{j}$ are the average margin and logit of class $j$ after the standard training, respectively.
```

> [!notation]
> - $c$ — the number of classes.
> - $\bar d_j$ — the average geometric margin of class $j$.
> - $\bar z_j$ — the average logit of class $j$. The source writes it `$\bar{\eta}_{j}$`.

## Remarks

The source defines the geometric margin of a feature point to the hyperplane of class $j$ as the class logit divided by the norm of the class weight vector, and reports the ordering as an empirical observation, not a theorem. The evidence comes from plots of average margins and logits on long-tailed benchmarks such as CIFAR-10-LT with imbalance factor 200 and ImageNet-LT; the paper does not report a controlled sweep of class frequencies.
