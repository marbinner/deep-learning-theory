---
type: result
summary: For a deep linear network with squared loss and a realizable linear target, the learning coefficient equals half the codimension of the set of weights whose product equals the target.
rigor: proved
kind: theorem
provenance: published
source: "[[pepinlehalleur2024geometry]]"
locator: "Theorem 8.6"
assumes: ["[[Deep linear network (definition)]]", "[[Realizable truth]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Analytic negative log likelihood]]", "[[A smooth prior positive at a true parameter]]"]
independent-of: [data, algorithm]
uses: ["[[Learning coefficient (definition)]]"]
quantity: ["[[Learning coefficient (definition)]]"]
models: ["[[Deep linear network]]"]
about: ["[[Singular learning theory]]", "[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] with $L$ weight matrices and positive integer layer widths $m_0 = d, m_1, \dots, m_L = c$, and let $\operatorname{mult}$ send a tuple of weights $(W^{(1)},\dots,W^{(L)})$ to their product $W^{(L)}\cdots W^{(1)}$. Let $B \in \mathbb{R}^{c \times d}$ be a linear target of rank $r \le \min_{0 \le l \le L} m_l$, so that the truth is [[Realizable truth|realizable]], and let the model's loss be the squared Frobenius distance from the product to $B$ (the negative log likelihood of the Gaussian model with unit variance up to an additive constant and a factor). Let the prior satisfy [[A smooth prior positive at a true parameter]].

Then the global [[Learning coefficient (definition)|learning coefficient]] of the model, truth and prior is

$$\Lambda = \frac{1}{2}\operatorname{codim} \operatorname{mult}^{-1}(B),$$

where $\operatorname{mult}^{-1}(B) \subset \mathbb{R}^p$ is the fiber of the product map over $B$ and the codimension is that of its top-dimensional irreducible components. Equivalently, the codimension equals the minimum over the components of the fiber of the codimension of the component in the parameter space.

> [!notation]
> - $\operatorname{mult}$ — the multiplication map from the tuple of weight matrices to the product $W^{(L)}\cdots W^{(1)}$; the fiber over $B$ is the set of weight tuples whose product is $B$.
> - $\operatorname{codim}$ — the codimension of a set in the parameter space, here that of the top-dimensional components of the fiber.
> - $r$ — the rank of the target matrix $B$, bounded by the smallest layer width.

```quote
#### Corollary 5.10 .

The numbers $C$, $\theta$ are invariant under permutations of $\underline{d}$.
[...]
The main result of [Aoy24] is then the computation of $\mathrm{rlct}(K^{\mathrm{DLN}}_{B})$, which thanks to our results we can reformulate cleanly as

#### Theorem 8.6 .

$$\mathrm{rlct}(K^{\mathrm{DLN}}_{B})=\frac{\codim\mathrm{mult}^{-1}(B)}{2}.$$

and, with the notations of Section 7,

$$\mathrm{rlcm}(K^{\mathrm{DLN}}_{B})=m^{2}\left\{\frac{\tilde{S}}{m}\right\}\left(1-\left\{\frac{\tilde{S}}{m}\right\}\right)$$
```

## Proof

In the source, Theorem 8.6 compares its explicit codimension formula (Theorem 7.10) with Aoyagi's calculation of the real log canonical threshold of the deep linear network loss, and identifies the two. The equality with half the codimension also follows from the general inequality that the threshold is at most half the codimension and from the explicit value.

## Remarks

- The source works over the reals or the complex numbers and lists the layer widths in a dimension vector; here the widths are written $m_l$ because $d$ is the input dimension, and the depth is $L$. Its loss is the squared Frobenius distance of the product from $B$; the Gaussian negative log likelihood is proportional to it, and a positive constant multiple does not change the threshold.
- The source proves that the codimension and the number of top-dimensional components are invariant under arbitrary permutations of the layer widths, although the variety and its dimension are not (Corollary 5.10, Remark 5.11). The explicit codimension is given by Theorem 7.10 and can grow with the widths: when all layer widths equal $d$ and the target is zero, it grows as $\frac{(L+1)}{L}\frac{d^2}{2}$ for fixed depth $L$ and large $d$, while for depth larger than $d$ it equals $d(d+1)/2$ and is independent of the depth (Example 7.12).
- The theorem is about the global threshold. The authors state that they expect the local threshold at every optimal parameter to equal half the local codimension, and leave that for future work (Remark 8.7). The result therefore does not by itself identify the coefficient at a particular trained minimum.
- The result is for a fixed finite architecture. It states how the coefficient depends on the layer widths, not what happens when those widths grow with the sample size.
