---
type: assumption
summary: A fraction of the retrieval set has its label replaced by another class drawn uniformly from the remaining classes.
axis: target
source: "[[kang2024incontext]]"
locator: "Section 2"
review: draft
---

A fraction $\rho$ of the retrieval set has its label replaced by another class drawn uniformly from the classes other than its true class. The replacement is made once per corrupted example.

```quote
We assume that the pre-defined retrieval set $\mathcal{D}$ is corrupted by various noise rates $r_{i}\in[0,1]$, yielding noisy retrieval set.
Specifically, we select $r_{i}\times|\mathcal{D}|$ demonstrations and flip each of label $y$ to $\bar{y}\in\{c_{1},...,c_{m}\}-\{y\}$ with uniform transition probability, following the previous study (Natarajan et al., 2013).
```

> [!notation]
> - $\rho$ — the noise rate: the fraction of the retrieval set whose labels are replaced; the source writes it `r_i`.
