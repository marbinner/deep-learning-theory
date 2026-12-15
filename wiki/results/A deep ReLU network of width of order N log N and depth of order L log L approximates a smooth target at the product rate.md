---
type: result
summary: A ReLU network of width of order N log N and depth of order L log L approximates a smooth target on the unit cube with uniform error of order N to the minus 2s over d times L to the minus 2s over d; the weights are unconstrained.
rigor: proved
kind: theorem
provenance: published
source: "[[lu2021smooth]]"
locator: "Theorem 1.1"
assumes: ["[[Target with bounded derivatives up to order s]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: ["[[Approximation error (definition)]]"]
quantity: ["[[Approximation error (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target $f^\star$ lie in $C^{s}([0,1]^{d})$ with integer smoothness $s$, and let $N$ and $L$ be any two positive integers. Then there is a [[Rectified linear activation|ReLU]] feed-forward network with width of order $N \log N$ and depth of order $L \log L$ — the source's explicit constants are $17s^{d+1}3^{d}d(N+2)\log_2(8N)$ and $18s^{2}(L+2)\log_2(4L)+2d$ — whose [[Approximation error (definition)|approximation error]] in the uniform norm on the cube is at most

$$C \lVert f^\star \rVert_{C^{s}([0,1]^{d})} \, N^{-2s/d} L^{-2s/d},$$

with $C$ an explicit constant that depends only on $s$ and $d$ ($85(s+1)^{d}8^{s}$ in the source). The weights of the network are unrestricted: the result says nothing about the Lipschitz constant of the network.

```quote
Given a smooth function $f\in C^{s}([0,1]^{d})$ with $s\in\mathbb{N}^{+}$, for any $N,L\in\mathbb{N}^{+}$, there exists a function $\phi$ implemented by a ReLU FNN with width $C_{1}(N+2)\log_{2}(8N)$ and depth $C_{2}(L+2)\log_{2}(4L)+2d$ such that $$\|\phi-f\|_{L^{\infty}([0,1]^{d})}\leq C_{3}\|f\|_{C^{s}([0,1]^{d})}N^{-2s/d}L^{-2s/d},$$ where $C_{1}=17s^{d+1}3^{d}d$, $C_{2}=18s^{2}$, and $C_{3}=85(s+1)^{d}8^{s}$.
```

> [!notation]
> - $s$ — the smoothness index of the target: the number of bounded derivatives the target has on the cube, an integer in the source's theorem.
> - $N$ — the width parameter of the approximation: the width of the network grows with $N$; the source writes it with the capital letter N.
> - $C$ — a constant that depends only on $s$ and $d$: the prefactor of the error bound; the source writes its three constants with the capital letter C and the subscripts one, two and three.

The depth parameter of the approximation — the depth of the constructed network grows with it — is written in the source with the letter the wiki reserves for the depth; it is a parameter of the statement, not the depth of the network.

## Proof

The source's Section 2.2: multivariate polynomials on grid cells are approximated by deep ReLU networks of width of order $N$ and depth of order $L$ with error of order $N^{-L}$, and local Taylor expansions of a smooth target supply the polynomials.

## Remarks

- This is the contrast case for the constrained setting: with no bound on the weights, the rate in the depth is $L^{-2s/d}$ up to a square, but the bound says nothing about how large the weights are, so the network's sensitivity to perturbations of the input is unconstrained.
- The prefactor is much larger than $d^{d}$ when $s \ge d$ (the source remarks this after the theorem), so the rate is asymptotic in $N$ and $L$ only; the logarithmic factors in width and depth can be reduced only by weakening the approximation error.
- The target class is $C^{s}$ with bounded derivatives up to order $s$ — the source's $\lVert f \rVert_{C^{s}}$ is the largest supremum norm of a partial derivative of order at most $s$ — not a Hölder ball of index $s$, which would add a Hölder condition on the derivatives of order $s$, and not a composition class, so the result does not address targets built as compositions of lower-dimensional maps.