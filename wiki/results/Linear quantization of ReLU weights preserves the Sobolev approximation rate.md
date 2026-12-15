---
type: result
summary: With a linear alphabet of Λ equally spaced weight values, a fixed-structure ReLU network approximates every L∞ Sobolev target of order s to error ε with depth O(log(1/ε)) and explicit weight and bit bounds.
rigor: proved
kind: theorem
provenance: published
source: "[[ding2019universal]]"
locator: "Theorem 2"
assumes: ["[[Target in the unit ball of a Sobolev space]]", "[[ReLU network with a finite set of weight values]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $\Lambda\ge2$ be the number of equally spaced weight values of the linear quantizer, so the maximum weight precision is $1/\Lambda$, and let $f^\star$ lie in the [[Target in the unit ball of a Sobolev space|unit ball of the $L^\infty$ Sobolev space]] $\mathcal{W}^{s,\infty}([0,1]^{d})$. For every $\varepsilon\in(0,1)$ there is a fixed ReLU network architecture that approximates $f^\star$ to uniform error at most $\varepsilon$ using weights from that alphabet, with

- depth $O(\log(1/\varepsilon))$;
- at most $O((\log(1/\varepsilon)+\log^{2}(1/\varepsilon)/\log\Lambda)(1/\varepsilon)^{d/s})$ weights;
- at most $O((\log\Lambda\log(1/\varepsilon)+\log^{2}(1/\varepsilon))(1/\varepsilon)^{d/s})$ bits.

```quote
For any $f\in\mathcal{F}_{d,n}$ , given weight maximum precision $\frac{1}{\lambda}$, there is a ReLU network with fixed structure that can approximate $f$ with any error $\epsilon\in(0,1)$, such that (i) the depth is $\mathcal{O}\left(\log\left(1/\epsilon\right)\right)$; (ii) the number of weights is $\mathcal{O}\left(\left(\log\left(1/\epsilon\right)+\frac{\log^{2}\left(1/\epsilon\right)}{\log\lambda}\right)\left(1/\epsilon\right)^{\frac{d}{n}}\right)$; (iii) the number of bits needed to store the network is $\mathcal{O}\left(\left(\log(\lambda)\log\left(1/\epsilon\right)+\log^{2}\left(1/\epsilon\right)\right)\left(1/\epsilon\right)^{\frac{d}{n}}\right)$.
```

> [!notation]
> - $\varepsilon$ — the approximation accuracy.

## Proof

Theorem 2 of [[ding2019universal]], proved in Appendix A.3 by the same construction as Theorem 1 with a different weight-approximation sub-network whose width and depth reflect the linear grid; the source states that a minimum resolution $1/\Lambda$ is the largest spacing of the linear alphabet.

## Remarks

- The depth improves to $O(\log(1/\varepsilon))$, while the number of weights differs from the nonlinear alphabet bound by the term $\log^{2}(1/\varepsilon)/\log\Lambda$.
- The paper's Section 7 says a matching lower bound for quantized networks is still missing and that the overhead relative to an unquantized network is $O(\log^{5}(1/\varepsilon))$ for constant $\Lambda$.
