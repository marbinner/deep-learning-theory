---
type: assumption
summary: The fixed first-layer weights of a random features model have independent standard normal entries.
axis: initialization
source: "[[dascoli2020double]]"
locator: "Section 2"
review: draft
---

The first-layer weights $w_1, \dots, w_m$ of the [[Random features model (definition)|random features model]] have independent standard normal entries, $w_j \sim \mathcal{N}(0, I_d)$. They are drawn once and are not trained.

```quote
${\bm{\theta}}_{i}$ is the $i^{th}$ random feature vector, i.e the $i^{th}$ column of the random feature matrix ${\mathbf{\Theta}}\in\mathbb{R}^{P\times D}$ whose elements are drawn i.i.d from $\mathcal{N}(0,1)$.
```

## Remarks

The source writes `D` for the input dimension and `P` for the number of features, and applies the activation to the inner product of a weight and an input divided by $\sqrt{d}$. It takes the randomness of these weights to stand for the randomness of the initialization of a network.
