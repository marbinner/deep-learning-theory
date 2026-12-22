---
type: assumption
summary: "The sample is larger than the input dimension by a factor of the inverse squared accuracy, and the learning rate is of the order of the cube of the accuracy over the square of the dimension, up to logarithms."
axis: regime
source: "[[tsikouras2026sgd]]"
locator: "Theorem 1, Section 3"
review: draft
---

Fix an accuracy $\varepsilon$ below a universal constant and a failure probability $\delta < 1/2$. The input dimension is at least two and the width $m$ is at least two. Up to a constant factor, the number of examples and the learning rate are

$$n \asymp \bigl(d + \log\tfrac1\delta\bigr) \frac{\log^4(1/\varepsilon)}{\varepsilon^2}, \qquad \eta \asymp \frac{\sqrt m}{\beta}\, \frac{\varepsilon^3}{D_1^2 \log^3(1/\varepsilon)}, \qquad D_1 = d + \log\frac{16 m}{\delta \varepsilon},$$

where $\beta$ is the length of the vector of the teacher.

```quote
i.i.d. Gaussian examples once, and run the SGD update (2) with the constant learning rate $\eta=\tau\sqrt{m}/\beta$, where $\tau\asymp\varepsilon^{3}/(D^{2}L^{3})$.
```

> [!notation]
> - $\varepsilon$ — the accuracy that the training is meant to reach.
> - $\delta$ — the probability with which the statement may fail.
> - $\beta$ — the length of the vector of the linear teacher.
> - $D_1$ — the input dimension plus a logarithm of the width.

## Remarks

- All sizes follow from the accuracy, which is chosen before training. A better accuracy needs a smaller start, more examples and a smaller learning rate.
- The factor $\sqrt m$ in the learning rate belongs to a network that is divided by $\sqrt m$.
