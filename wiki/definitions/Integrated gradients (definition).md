---
type: definition
kind: procedure
summary: The attribution that integrates the gradient along the straight line from a baseline to the input, one entry per input feature.
source: "[[sundararajan2017axiomatic]]"
locator: "Eq. (1)"
review: draft
---

Let $f:\mathbb{R}^d\to\mathbb{R}$, an input $x$ and a baseline $x'$. The **integrated gradient** [[Attribution of a prediction|attribution]] of the prediction at $x$ relative to $x'$ has entries

$$a_i = (x_i-x'_i)\int_{0}^{1}\frac{\partial f\bigl(x'+\alpha(x-x')\bigr)}{\partial x_i}\,\mathrm{d}\alpha ,$$

for $i=1,\ldots,d$: the gradient at every point of the straight line from $x'$ to $x$, accumulated along the line and scaled by the difference between the input and the baseline.

```quote
The integrated gradient along the $i^{th}$ dimension for an input $x$ and baseline $x^{\prime}$ is defined as follows. Here, $\tfrac{\partial F(x)}{\partial x_{i}}$ is the gradient of $F(x)$ along the $i^{th}$ dimension.

$$\small\mathsf{IntegratedGrads}_{i}(x)::=(x_{i}-x^{\prime}_{i})\times\int_{\alpha=0}^{1}\tfrac{\partial F(x^{\prime}+\alpha\times(x-x^{\prime}))}{\partial x_{i}}~d\alpha$$
```

> [!notation]
> - $\alpha$ — the position along the straight line from the baseline to the input, from $0$ to $1$.

## Remarks

- The source writes the method's entries as `IntegratedGrads_i`; this note writes $a_i$, the entry of the [[Attribution of a prediction|attribution]].
- In practice the integral is approximated by a sum over equally spaced points on the line, and the source reports that 20 to 300 steps are enough for its applications within 5%.
- The definition leaves the baseline $x'$ free, and the source discusses how to choose one for each kind of model.
