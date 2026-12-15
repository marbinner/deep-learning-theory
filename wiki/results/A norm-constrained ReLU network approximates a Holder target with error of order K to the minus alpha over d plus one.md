---
type: result
summary: A norm-constrained ReLU network with enough width and logarithmic depth approximates a Hölder target with worst-case uniform error of order the norm budget to the minus alpha over d plus one.
rigor: proved
kind: theorem
provenance: published
source: "[[jiao2023approximation]]"
locator: "Theorem 3.2, part (1)"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[Rectified linear activation]]", "[[The weights of a ReLU network satisfy an induced infinity-norm product bound]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: ["[[Approximation error (definition)]]"]
quantity: ["[[Approximation error (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target lie in the unit ball of the Hölder class of index $\alpha = r + \beta$ on the unit cube, as in [[Target in a Holder ball on the unit cube]], and let the network range over the class of [[Rectified linear activation|ReLU]] networks of width $W$, depth $L$ and norm constraint $\kappa(\theta) \le \kappa_\star$: the product over the layers of the induced infinity norms of the weights and bias, each taken at least as one, times the norm of the output matrix, at most the budget $\kappa_\star \ge 1$. If the width is at least $c\,\kappa_\star^{(2d+\alpha)/(2d+2)}$ and the depth at least $2\lceil \log_2(d+r)\rceil + 2$, then the worst-case [[Approximation error (definition)|approximation error]] over the class satisfies

$$\sup_{f} \inf_{g} \lVert f - g \rVert_{C([0,1]^{d})} \lesssim \kappa_\star^{-\alpha/(d+1)},$$

the supremum over the unit ball of the target class and the infimum over the network class, and with a constant that depends only on $d$ and $\alpha$. The norm constraint therefore costs the rate: without it the depth alone reaches the Hölder rate, while here the budget $\kappa_\star$ enters the exponent.

```quote
There exists $c>0$ such that for any $K\geq 1$, any $W\geq cK^{(2d+\alpha)/(2d+2)}$ and $L\geq 2\lceil\log_{2}(d+r)\rceil+2$, $$\mathcal{E}(\mathcal{H}^{\alpha},\mathcal{N}\mathcal{N}(W,L,K))\lesssim K^{-\alpha/(d+1)}.$$
```

> [!notation]
> - $c$ — a constant that depends only on $d$ and $\alpha$; the source writes it with the letter c.

> [!notation]
> - $g$ — the function computed by a network of the constrained class: the infimum runs over the functions of the class; the source writes the network with the Greek letter phi, which the wiki writes as $\varphi$ for the activation, so this note writes the computed function with $g$.

## Proof

The source's Section 3.1: an explicit construction that approximates local Taylor polynomials by networks whose layer norms are controlled one layer at a time, following the constructions for the quadratic function and then monomials.

## Remarks

- The norm here is the induced infinity norm of each layer's weights and bias, not the spectral norm or the [[Split spectral norm product]]; the three constraints are related but not the same, and this paper's bound is the one stated in the infinity-norm product.
- The paper recalls (Section 3) that by Huster et al. [2019] some $1$-Lipschitz functions such as $|x|$ are not representable in the class for any budget below $2$, so the constraint can rule out exact representation even of simple functions.
- The width requirement grows with the budget, and the matching lower bound (the source's Theorem 3.2, part 2, [[A norm-constrained ReLU network cannot approximate a Holder target faster than K root L to the minus two alpha over d minus two alpha]]) has a different exponent, so the two bounds leave a gap that the source lists as future work.