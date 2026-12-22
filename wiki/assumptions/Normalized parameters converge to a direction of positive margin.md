---
type: assumption
summary: Along the run the normalized parameters converge to one direction, that direction classifies every training example correctly, and the parameters stay away from the origin.
axis: trajectory
source: "[[gronich2026implicit]]"
locator: "Section 2.3, (T1) and (T2)"
uses: ["[[Homogeneous network]]", "[[Maximum-margin problem for homogeneous networks]]"]
review: draft
---

The parameters are bounded away from zero from some time on, and the direction converges:

$$\frac{\theta_t}{\lVert \theta_t \rVert} \to \bar\theta \quad \text{as } t \to \infty , \qquad \text{with} \qquad \min_i q_i(\bar\theta) > 0 .$$

The limit direction $\bar\theta$ then classifies every training example correctly, with a margin that does not shrink to zero.

> [!notation]
> - $\bar\theta$ — the limit of the normalized parameters.

```quote
Directional Convergence: $\frac{\bm{\theta}_{t}}{\left\lVert\bm{\theta}_{t}\right\rVert}$ converges to some $\bar{\bm{\theta}}$ with a positive margin $\min_{i\in[m]}y_{i}f(\mathbf{x}_{i};\bar{\bm{\theta}})>0$. [...] We note the question of convergence is typically decoupled from that of implicit bias, and results on implicit bias often assume convergence.
```

## Remarks

- This is a condition on what training does and not on how it is set up. Nothing in the source says which runs of Muon or Adam meet it. For gradient descent the convergence of the direction was proved after the first results that assumed it, as the source recalls, and it asks for such a proof for Adam and Muon.
- [[Training loss below the separation threshold]] asks for less: it gives one time at which the training set is separated, and lets the direction go on turning.
- The source checks the condition in its experiments. On MNIST the cosine between the parameters and the last iterate is above 0.99 throughout the second half of training, for every optimizer. That is consistent with convergence and does not prove it.
