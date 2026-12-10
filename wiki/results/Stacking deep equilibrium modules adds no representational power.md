---
type: result
summary: Two stacked deep equilibrium modules compute the same function as one equilibrium module on the concatenated hidden state, so stacking adds no representational power.
rigor: proved
kind: theorem
provenance: published
source: "[[bai2019deep]]"
locator: "Theorem 2"
about: ["[[Deep equilibrium models]]"]
assumes: ["[[Deep equilibrium model]]", "[[Stable equilibrium layer]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Let one [[Deep equilibrium model]] have a stable layer $f_{\theta_1}$ with hidden state in $\mathbb{R}^r$, and let a second have a stable layer $v_{\theta_2}$ that maps the output of the first to $\mathbb{R}^q$. Then there is a single layer $\Gamma$ on the concatenated state in $\mathbb{R}^{r+q}$, with parameters the union of $\theta_1$ and $\theta_2$, whose equilibrium has the second module's output in its last $q$ coordinates. Stacking the two modules therefore computes the same function as one equilibrium module, and repeating the construction covers any finite stack.

> [!notation]
> - $r$ — the dimension of the hidden state of the first module.
> - $q$ — the dimension of the output of the second module.
> - $v_{\theta_2}$ — the layer of the second module.
> - $\Gamma$ — the single layer on the concatenated state whose equilibrium reproduces the stack.

```quote
(Universality of “single-layer” DEQs.) Let $\mathbf{x}_{1:T}\in\mathbb{R}^{T\times p}$ be the input sequence, and $\theta^{[1]},\theta^{[2]}$ the sets of parameters for stable transformations $f_{\theta^{[1]}}:\mathbb{R}^{r}\times\mathbb{R}^{p}\rightarrow\mathbb{R}^{r}$ and $v_{\theta^{[2]}}:\mathbb{R}^{d}\times\mathbb{R}^{r}\rightarrow\mathbb{R}^{d}$, respectively.
```

## Proof

The source proves the theorem in Appendix B: it defines $\Gamma$ to apply $f_{\theta_1}$ to the first block of the concatenated state and $v_{\theta_2}$ to the second block together with the first, and shows that the concatenation of the two equilibria is a fixed point of $\Gamma$.

## Remarks

- The theorem is about representational capacity, not about training: it says that a single module can express what a stack expresses, not that the single module is as easy to train.
- The source writes the output dimension as `d` and the input dimension as `p`; this note writes $q$ for the output dimension and $d$ for the input dimension, as the wiki does.
