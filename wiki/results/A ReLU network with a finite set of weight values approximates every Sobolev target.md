---
type: result
summary: Given Λ distinct weight values, a fixed-structure ReLU network approximates every L∞ Sobolev target of order s to error ε with explicit depth, weight and bit bounds.
rigor: proved
kind: theorem
provenance: published
source: "[[ding2019universal]]"
locator: "Theorem 1"
assumes: ["[[Target in the unit ball of a Sobolev space]]", "[[ReLU network with a finite set of weight values]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $\Lambda\ge2$ be the number of distinct weight values and let the target $f^\star$ lie in the [[Target in the unit ball of a Sobolev space|unit ball of the $L^\infty$ Sobolev space]] $\mathcal{W}^{s,\infty}([0,1]^{d})$. For every $\varepsilon\in(0,1)$ there is a fixed ReLU network architecture, independent of $f^\star$, and a setting of its weights in a set of $\Lambda$ values such that the network approximates $f^\star$ to uniform error at most $\varepsilon$, with

- depth $O(\Lambda\log^{1/(\Lambda-1)}(1/\varepsilon)+\log(1/\varepsilon))$;
- at most $O(\Lambda\log^{1/(\Lambda-1)+1}(1/\varepsilon)(1/\varepsilon)^{d/s})$ weights;
- at most $O(\Lambda\log\Lambda\log^{1/(\Lambda-1)+1}(1/\varepsilon)(1/\varepsilon)^{d/s})$ bits needed to store the network.

```quote
For any $f\in\mathcal{F}_{d,n}$ , given $\lambda$ distinct weights, there is a ReLU network with fixed structure that can approximate $f$ with any error $\epsilon\in(0,1)$, such that (i) the depth is $\mathcal{O}\left(\lambda\log^{\frac{1}{\lambda-1}}\left(1/\epsilon\right)+\log\left(1/\epsilon\right)\right)$; (ii) the number of weights is $\mathcal{O}\left(\lambda\log^{\frac{1}{\lambda-1}+1}\left(1/\epsilon\right)\left(1/\epsilon\right)^{\frac{d}{n}}\right)$; (iii) the number of bits needed to store the network is $\mathcal{O}\left(\lambda\log\left(\lambda\right)\log^{\frac{1}{\lambda-1}+1}\left(1/\epsilon\right)\left(1/\epsilon\right)^{\frac{d}{n}}\right)$.
```

> [!notation]
> - $\varepsilon$ — the approximation accuracy.

## Proof

Theorem 1 of [[ding2019universal]]: the source approximates the target by Taylor polynomials on a grid, implements approximate multiplication with sub-networks using only two weight values, and realizes each real weight of the resulting network by a sub-network of at most $\Lambda$ distinct values; Appendix A.2 gives the complete construction.

## Remarks

- The architecture is fixed for the whole Sobolev ball and only the weights depend on the target; [[Linear quantization of ReLU weights preserves the Sobolev approximation rate]] gives the corresponding bound when the $\Lambda$ values are equally spaced.
- Only the weights are quantized; the activations are not rounded, as the paper states explicitly in Section 2.
