---
type: definition
kind: quantity
summary: The learning rate times the number of training examples over the batch size, the scale of the random fluctuations of the SGD trajectory.
source: "[[smith2018bayesian]]"
locator: "Section 5, Eq. (13)"
review: draft
---

For [[Stochastic gradient descent (definition)|stochastic gradient descent]] with learning rate $\eta$ on a training set of $n$ examples and batches of size $B$, the **noise scale** is

$$\gamma = \eta \left( \frac{n}{B} - 1 \right) \approx \frac{\eta n}{B},$$

the scale of the random fluctuations of the parameter trajectory in the stochastic differential equation that the iteration discretizes.

> [!notation]
> - $\gamma$ — the noise scale: the constant that multiplies the gradient covariance in the noise term of the stochastic differential equation, not the variance of a gradient update.

```quote
Rearranging, the SGD noise scale $g=\epsilon(\frac{N}{B}-1)\approx\epsilon N/B$. The noise scale falls when the batch size increases, consistent with our earlier observation of an optimal batch size $B_{opt}$ while holding the other hyper-parameters fixed. Notice that one would equivalently observe an optimal learning rate if one held the batch size constant. A similar analysis of the SGD was recently performed by Mandt et al. (2017), although their treatment only holds near local minima where the covariances $F(\omega)$ are stationary.
```

## Remarks

- The source writes `g` for the noise scale, `$\epsilon$` for the learning rate and `N` for the number of training examples; they are $\gamma$, $\eta$ and $n$ here. The source's `$B_{opt}$` is the batch size at which the test accuracy is highest.
- [[jastrzebski2018three]] write the ratio $\eta/B$ itself as the noise, without the factor $(n/B - 1)$; the two differ by the training-set size, since the source's definition is $\eta(n/B - 1)\approx\eta n/B$, which is $n$ times the ratio. They are proportional for a fixed training set and are not the same quantity.
- The quantity is the scale of the fluctuations in the stochastic differential equation, not the variance of a gradient update, and not the batch size at which a larger batch stops helping; that second scale is a different quantity.
