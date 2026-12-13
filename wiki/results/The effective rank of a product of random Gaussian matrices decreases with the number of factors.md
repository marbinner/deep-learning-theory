---
type: result
summary: For a linear network whose layers are i.i.d. Gaussian in the infinite-width limit, the effective rank of the product of its weight matrices decreases monotonically with the number of layers.
rigor: proved
kind: theorem
provenance: published
source: "[[huh2023low]]"
locator: "Theorem 3.1 and Appendix H"
assumes: ["[[Deep linear network (definition)]]", "[[Independent identically distributed Gaussian layers]]"]
independent-of: [data, target, objective, algorithm, regime]
shows: ["[[Low-rank bias]]"]
quantity: ["[[Effective rank of a matrix (definition)]]"]
models: ["[[Matrix factorization]]"]
supports: ["[[Deeper networks map more parameter volume to low-rank embeddings]]"]
review: draft
---

Consider a [[Deep linear network (definition)|deep linear network]] whose layers $W_1, \dots, W_d$ are drawn i.i.d. from the same Gaussian distribution, and let $\rho$ be the [[effective rank of a matrix (definition)|effective rank]] of Definition 2.1 of [[huh2023low]]. In the limit $\mathrm{dim}(W) \to \infty$, where $d$ is the number of layers,

$$\rho\left(W_d W_{d-1} \cdots W_1\right) \le \rho\left(W_{d-1} \cdots W_1\right) ,$$

that is, the effective rank of the product decreases monotonically as the number of factors grows.

> [!notation]
> - $\mathrm{dim}(W)$ — the dimension of the layers, which the theorem sends to infinity.

```quote
Let $\rho$ be the effective rank measure defined in Definition 2.1. For a linear neural network with $d$-layers, where the parameters are drawn from the same Normal distribution $\{W_{i}\}_{i=1}^{d}\sim\mathcal{W}$, the effective rank of the weights monotonically decreases when increasing the number of layers when $dim(W)\rightarrow\infty$,
```

## Proof

In the source, Appendix H: the proof uses random matrix theory, the asymptotic singular-value density of a product of independent Gaussian matrices, and the monotonicity of the spectral entropy under that density.

## Remarks

- The result is asymptotic in the width and specific to i.i.d. Gaussian layers. The source says its "preliminary theory depends on many assumptions, such as infinite width networks and the distribution of the weights", and reports that the empirical spectral distribution of finite-width models is well approximated by random matrix theory in practice (Appendix B of [[huh2023low]]).
- The theorem concerns the effective rank of the weights at initialization, not of the trained solution; it is evidence for [[Deeper networks map more parameter volume to low-rank embeddings]] in the linear case.
- The source writes the layers as `W_1, ..., W_d` and the depth as `d`; this wiki's depth is $L$ and its layers are $W^{(l)}$. The theorem's $\rho$ is the effective rank of [[Effective rank of a matrix (definition)]], without the exponentiation that [[razin2020implicit]] keep.
