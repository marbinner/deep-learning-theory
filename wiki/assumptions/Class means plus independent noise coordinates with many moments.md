---
type: assumption
summary: "An input is one of a fixed number of means of bounded norm plus noise whose coordinates are independent copies of one variable with mean zero, variance one and many finite moments."
axis: data
source: "[[gheissari2025universality]]"
locator: "Eq. (1.2), Assumption 1"
review: draft
---

There is a fixed number of classes with fixed probabilities. An input is the mean of its class, a vector in $\mathbb{R}^d$ whose norm stays bounded as $d$ grows, plus noise. The coordinates of the noise are independent draws from one distribution with mean zero and variance one, and this distribution has a finite number of moments that depends on how fast the derivatives of the loss grow. With one class of mean zero, the inputs have independent and identically distributed coordinates.

```quote
Suppose that the data distribution $\mathcal{P}_{X}$ is a $k$-component mixture distribution with class means $\bm{\mu}=(\mu^{1},...,\mu^{k})$ where $\mu^{a}\in\mathbb{R}^{d}$ for all $a\in[k]$, weights $(p_{a})_{a\in[k]}$, and
[...]
where $Y\in\mathbb{R}^{d}$ has $Y_{i}$ i.i.d. drawn from some distribution $\nu$ with mean zero and variance $\sigma^{2}$.
```

## Remarks

- If the derivatives of the loss grow with power `q` of the projections, the source asks for the larger of `20q+4` and `q^2+4` moments, and says that it did not try to make this number small.
- The source says that the coordinates may have different distributions with the same mean and variance, and that their independence is essential to the proof (Section 1.4).
