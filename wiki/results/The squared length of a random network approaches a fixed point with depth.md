---
type: result
summary: In a wide fully connected network with Gaussian weights and biases at initialization, the average squared preactivation of a layer approaches the fixed point of the length map exponentially with depth.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 2, eq. (3) and Section 3, eqs. (6) and (7)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Bounded activation]]", "[[Asymptotic depth]]"]
independent-of: [data, target, objective, algorithm]
quantity: ["[[Squared length of a layer at initialization]]"]
uses: ["[[Correlation of two inputs after l layers]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a fully connected network have $L$ layers with the [[Gaussian initialization of a fully connected network|Gaussian initialization]] of its weights and biases, let every hidden width be large ([[Wide hidden layers]]), and let the activation be bounded ([[bounded activation]]). Then the length map has a fixed point $q^\star$, and if $q^{(l)}$ is close to it and the depth is large enough for the exponential rate to have set in ([[Asymptotic depth]]), the distance $\varepsilon^{(l)} = q^{(l)} - q^\star$ from it obeys

$$q^{(l)} = q^\star + \varepsilon^{(l)}, \qquad \varepsilon^{(l+1)} = \Bigl(\chi_1 + \sigma_w^2\, \mathbb{E}_\zeta\bigl[\varphi''(\sqrt{q^\star}\zeta)\, \varphi(\sqrt{q^\star}\zeta)\bigr]\Bigr) \varepsilon^{(l)} + O\bigl((\varepsilon^{(l)})^2\bigr) .$$

The factor multiplying $\varepsilon^{(l)}$ is a constant that depends on the activation and on the variances only, so the recurrence has an exponential solution for large $l$, at a depth scale that the source gives in its eq. (7). The statement says nothing about a network of finite width, and the source takes the mean-field approximation, that each layer's preactivations are Gaussian, as given.

```quote
$$q_{aa}^{l}=\sigma_{w}^{2}\int\mathcal{D}z\phi^{2}\left(\sqrt{q_{aa}^{l-1}}z\right)+\sigma_{b}^{2}$$

(3)

where $\int\mathcal{D}z=\frac{1}{\sqrt{2\pi}}\int dze^{-\frac{1}{2}z^{2}}$ is the measure for a standard Gaussian distribution. Together these equations completely describe the evolution of a single input through a mean field neural network. For any choice of $\sigma_{w}^{2}$ and $\sigma_{b}^{2}$ with bounded $\phi$, eq. 3 has a fixed point at $q^{*}=\lim_{l\to\infty}q_{aa}^{l}$.

[...]

We see, in fig. 1 (b) and (c), that the manner in which both $q_{aa}^{l}$ approaches $q^{*}$ and $c_{ab}^{l}$ approaches $c^{*}$ is exponential over many orders of magnitude.
```

> [!notation]
> - $\varepsilon^{(l)}$ — the difference between the squared length of layer $l$ and its fixed point.

## Derivation

The source expands the length map about its fixed point to first order in $\varepsilon^{(l)}$ (Appendix 7.1), which gives the recurrence above with the coefficient of eq. (6), and reads the exponential rate off it as eq. (7). The derivation is not a proof about a finite network: the mean-field approximation replaces the empirical distribution of the preactivations of a layer by a Gaussian with the same first two moments, and the paper takes that approximation as given (Section 2). The statement holds in the limit of large width, in which the average over the units of a layer concentrates on the expectation over that Gaussian.

## Remarks

- The fixed point exists for every pair of variances when the activation is bounded, as the source states; for an unbounded activation such as the rectifier the length map can lack a fixed point, which the source notes in Section 6 limits the framework.
- The source also reports the depth scale of the approach, its eq. (7); the wiki names the correlation scale and not this one.
- The result is about the forward pass at initialization. It does not say that the squared length stays at its fixed point during training.
