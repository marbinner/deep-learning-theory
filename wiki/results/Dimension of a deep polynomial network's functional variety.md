---
type: result
summary: "The dimension of the functional variety of a deep polynomial network is bounded by the number of parameters and by the ambient space; for high activation degree it equals the parameter bound when hidden widths are greater than one."
rigor: proved
kind: theorem
provenance: published
source: "[[kileel2019expressive]]"
locator: "Theorem 14"
assumes: ["[[Deep polynomial network (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Dimension of a neuromanifold]]"]
uses: ["[[Neuromanifold (definition)]]"]
review: draft
---

Let a [[Deep polynomial network (definition)|deep polynomial network]] have depth $L$, widths $m_0=d,\ldots,m_L=c$ and activation degree $r$, and let $\mathcal{M}_{m,r}$ be the Zariski closure of the set of polynomials it computes (its functional variety). Then

$$\dim \mathcal{M}_{m,r} \le \min\left( c + \sum_{l=1}^{L}(m_{l-1}-1)m_l,\; c \binom{d + r^{L-1} - 1}{r^{L-1}} \right).$$

For fixed widths with $m_l>1$ for every hidden layer $1\le l\le L-1$, conditional on Conjecture 16 of the source there exists a threshold $\tilde r$ such that equality holds in the bound for every $r>\tilde r$. Unconditionally, for such widths there exist infinitely many sequences of layer activation degrees $(r_{L-1},\ldots,r_1)$ for which the image has dimension $c+\sum_{l=1}^{L}(m_{l-1}-1)m_l$.

```quote
#### Theorem 14 (Naive bound and equality for high activation degree) .

If $\bm{d}=(d_{0},\ldots,d_{h})$, then

$$\dim\mathcal{V}_{\bm{d},r}\leq\min\left(d_{h}+\sum_{i=1}^{h}(d_{i-1}-1)d_{i},\,d_{h}\binom{d_{0}+r^{h-1}-1}{r^{h-1}}\right).$$

(11)

Conditional on Conjecture 16, for fixed $\bm{d}$ satisfying $d_{i}>1$ ($i=1,\ldots,h-1$), there exists $\tilde{r}=\tilde{r}(\bm{d})$ such that whenever $r>\tilde{r}$, we have an equality in (11).
Unconditionally, for fixed $\bm{d}$ satisfying $d_{i}>1$ ($i=1,\ldots,h-1$), there exist infinitely many $(r_{h-1},r_{h-2},\ldots,r_{1})$ such that the image of $(W_{h},\ldots,W_{1})\mapsto W_{h}\rho_{r_{h-1}}W_{h-1}\rho_{r_{h-2}}\ldots\rho_{1}W_{1}x$
has dimension $d_{h}+\sum_{i}(d_{i-1}-1)d_{i}$.
```

> [!notation]
> - $\mathcal{M}_{m,r}$ — the functional variety, the Zariski closure of the polynomial maps computed by the architecture.
> - $\tilde r$ — the activation-degree threshold beyond which equality holds, conditional on the source's Conjecture 16.
> - $c$ — the output dimension $m_L$.

## Proof

The source proves the upper bound in Section 4 (Theorem 14; proof in Appendix A) by counting parameters after accounting for the generic fiber; the first term is the parameter count minus the scaling symmetries of the hidden layers, and the second is the dimension of the ambient space of vector-valued homogeneous polynomials of degree $r^{L-1}$. The conditional equality follows by induction on the depth using Proposition 15 and Conjecture 16, while the unconditional statement varies the activation degrees from layer to layer so that the needed powers become linearly independent. The source notes that its Proposition 15 proves the required linear independence for sufficiently large degree at each step, and Conjecture 16 asserts that the threshold can be chosen to depend only on the input dimension and number of polynomials.

## Remarks

- The source's first term is written `d_h+\sum_{i=1}^{h}(d_{i-1}-1)d_i`; in this page's notation `L=h`, $m_0=d$, $m_L=c$, so it is the number of parameters $\sum_{l=1}^{L}m_{l-1}m_l$ minus the symmetry dimension $\sum_{l=1}^{L-1}m_l$.
- The dimension is not the number of parameters in general: the hidden scaling symmetries give a fiber of dimension at least $\sum_{l=1}^{L-1}m_l$ (Lemma 13), and the dimension in the second term is capped by the ambient polynomial space.
- For $L=1$ the network is linear and the bound reduces to the determinantal variety dimension $d_{\min}(d+c-d_{\min})$ with $r=1$; see Example 2 of the source.
- The result does not say anything about optimization or generalization; it measures the size of the exact function space. The source's Theorem 10 and Theorem 19 instead bound filling widths, and Section 4 uses the dimension to study expressivity.
