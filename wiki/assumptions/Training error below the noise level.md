---
type: assumption
summary: The model fits the training sample by a positive margin below the noise level, which is what the law of robustness is about.
axis: algorithm
source: "[[bubeck2023universal]]"
locator: "Theorem 4 and Eq. (2.12)"
review: draft
---

The function that the procedure returns has mean squared error on the training sample at most $\sigma^2 - \varepsilon$, where $\sigma^2$ is the [[positive noise level]] and $\varepsilon > 0$ is a tolerance:

$$\frac{1}{n}\sum_{i=1}^{n}\left(f(x_i) - y_i\right)^2 \le \sigma^2 - \varepsilon .$$

```quote
Then, with probability at least $1-\delta$ with respect to the sampling of the data, one has simultaneously for all $f\in\mathcal{F}$:

$$\frac{1}{n}\sum_{i=1}^{n}(f(x_{i})-y_{i})^{2}\leq\sigma^{2}-\epsilon\,\,\Rightarrow\,\,\mathrm{Lip}(f)\geq\frac{\epsilon}{\sigma\sqrt{C_{2}c}}\times\sqrt{\frac{nd}{p\log(1+60WJ\epsilon^{-1})+\log(4/\delta)}}\,.$$
```

> [!notation]
> - $\varepsilon$ — the tolerance: the amount by which the mean squared error on the sample falls below the noise level.

## Remarks

- The condition is about the value of the training error that is reached, not about how it is reached: it says nothing about the optimizer, the initialization or the number of steps. The wiki files it under the algorithm because it is the property of the run that the law of robustness uses, and it is the condition that a run stopped early, at the noise level, would not meet.
- The source's symbol for the tolerance is `\epsilon`; this note writes $\varepsilon$.
- The source notes that a smaller training error than the noise level can only be reached by correlating with the noise in the labels, which is the mechanism of its proof.
