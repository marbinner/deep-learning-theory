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

and usually $B \ll n$, in which case $\gamma \approx \eta n / B$. The source states that the magnitude of the random fluctuations of the training dynamics is controlled by the noise scale.

```quote
They also proved that the “noise scale” $g=\epsilon(\frac{N}{B}-1)$, where $\epsilon$ is the learning rate, $N$ the training set size and $B$ the batch size. This noise scale controls the magnitude of the random fluctuations in the training dynamics.
```

```figure
id: noise-scale-vs-batch-size
title: The noise scale γ of the SGD trajectory against the batch size B
about: The noise scale γ = η(n/B − 1) of Section 2 of Smith, Kindermans, Ying and Le, "Don't Decay the Learning Rate, Increase the Batch Size" (2018), against the batch size B. The paper states the formula and its approximation γ ≈ η n/B under B ≪ n, and raises the batch size only to B ≲ n/10 before it decays the learning rate; the figure draws the exact curve over B from 1 to 1280000, the number of ImageNet examples of its largest runs, and the approximation over the part where B ≤ n/10, both ranges being the figure's own choice and not ones the paper draws. The vertical line marks B = n, where the exact curve is zero. The controls are the learning rate η and the number of training examples n; at the defaults η = 0.1 and n = 10000 the exact curve falls from 999.9 at B = 1 to 0 at B = n, while the vertical gap between the two curves is exactly η at every B and so is too small to see on this axis.
x: batch size *B* | 1 .. 1280000 | log
y: noise scale *γ* | 0 .. 1000
control: eta | learning rate *η* | 0.01 .. 1 step 0.01 | 0.1
control: n | number of training examples *n* | 1000, 10000, 100000, 1280000 | 10000
let: small = n / 10
series: exact, *η*(*n*/*B* − 1) | eta * (n / x - 1)
series: approximation *η n*/*B* | if(x <= small, eta * n / x, nan) | grey
rule: x = n | the batch equals the sample
```

> [!notation]
> - $\gamma$ — the noise scale of the SGD trajectory.

## Remarks

- With momentum the source divides the learning rate by one minus the momentum coefficient before applying the formula above, which reduces to it as the coefficient goes to zero (Section 4, Equations 4 and 5). The source calls the learning rate divided by one minus the coefficient the effective learning rate.
- The source writes the learning rate `$\epsilon$` and the number of training examples `$N$`; the wiki writes them $\eta$ and $n$. The source writes the noise scale `$g$`, which this note writes $\gamma$ to keep it apart from the stochastic gradient. The source writes the batch size `$B$`, as the wiki does.
- The definition is the one the source attributes to earlier work of its first author with Le; the wiki takes the formula from the passage quoted above.
- The scale comes from the stochastic differential equation the source uses to model SGD (Section 2): the equation's noise term has zero mean, and its correlation at two instants is the noise scale times a matrix of the covariances in gradient fluctuations between different parameters times a Dirac delta of the time difference.
