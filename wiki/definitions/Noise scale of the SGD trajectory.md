---
type: definition
kind: quantity
summary: The quantity γ = η(n/B − 1) fixed by the learning rate, the number of training examples and the batch size, which sets the scale of the random fluctuations of an SGD trajectory.
source: "[[smith2018decay]]"
locator: "Section 2"
review: draft
---

With learning rate $\eta$, $n$ training examples and batches of size $B$, the **noise scale of the SGD trajectory** is

$$\gamma = \eta \left( \frac{n}{B} - 1 \right),$$

and when $B \ll n$ it is approximately $\gamma \approx \eta n / B$. The source states that the magnitude of the random fluctuations of the training dynamics is controlled by this quantity.

```quote
They also proved that the “noise scale” $g=\epsilon(\frac{N}{B}-1)$, where $\epsilon$ is the learning rate, $N$ the training set size and $B$ the batch size. This noise scale controls the magnitude of the random fluctuations in the training dynamics.
```

> [!notation]
> - $\gamma$ — the noise scale of the SGD trajectory.

## Remarks

- With momentum the source divides the learning rate by one minus the momentum coefficient before applying the formula above, which reduces to it as the coefficient goes to zero (Section 4, Equations 4 and 5). The source calls the learning rate divided by one minus the coefficient the effective learning rate.
- The source writes the learning rate `$\epsilon$` and the number of training examples `$N$`; the wiki writes them $\eta$ and $n$. The source writes the noise scale `$g$`, which this note writes $\gamma$ to keep it apart from the stochastic gradient. Its symbol `$B$` for the batch size is the wiki's.
- The definition is the one the source attributes to earlier work of its first author with Le; the wiki takes the formula from the passage quoted above.
- The scale is a property of the trajectory and not of a single step: it is the variance of the noise term in the stochastic differential equation that the source uses to model SGD.
