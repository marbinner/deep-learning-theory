---
type: result
summary: A linearized shallow network with q≥1 approximates a Sobolev unit ball of order (d+2q+1)/2 at bit rate (N_bits/log N_bits)^{-1/2-(2q+1)/(2d)}, matching N_bits^{-1/2-(2q+1)/(2d)} up to a log factor.
rigor: proved
kind: corollary
provenance: published
source: "[[mao2026neural]]"
locator: "Corollary 6 and Theorem 8"
assumes: ["[[Target in the unit ball of an L2 Sobolev space]]", "[[Parameters of a network are encoded with binary bits]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $q\ge1$ be the order of the linearized shallow network with activation $t\mapsto\max\{t,0\}^{q}$, let $d$ be the dimension and let $s=(d+2q+1)/2$. On the [[Target in the unit ball of an L2 Sobolev space|unit ball]] of $\mathcal{W}^{s,2}([0,1]^{d})$, the linearized shallow network estimator with fixed quasi-uniform inner parameters approximates with error at most a constant times $(N_{\mathrm{bits}}/\log N_{\mathrm{bits}})^{-1/2-(2q+1)/(2d)}$ when its free outer coefficients are stored in $N_{\mathrm{bits}}$ bits, and every encoding into $N_{\mathrm{bits}}$ bits has worst-case error at least a constant times $N_{\mathrm{bits}}^{-1/2-(2q+1)/(2d)}$.

```quote
Let $N_{\bm{b}}\in\mathbb{N}$. The operator $T_{N}$ in Theorem 8 induces a binary bits approximation for functions in $\mathbb{B}\big(\mathcal{H}^{\frac{d+2k+1}{2}}(\Omega)\big)$ $$\{0,1\}^{N_{\bm{b}}}\mapsto T_{N}(f)^{[\tau]}$$ such that $$\left\|f-T_{N}(f)^{[\tau]}\right\|_{L^{2}(\Omega)}\lesssim\|f\|_{\mathcal{H}^{\frac{d+2k+1}{2}}(\Omega)}\left({\frac{N_{\bm{b}}}{\log_{2}N_{\bm{b}}}}\right)^{-\frac{1}{2}-\frac{2k+1}{2d}},$$ and the corresponding lower bound is $$\inf\limits_{\psi,\phi}\sup\limits_{f\in\mathbb{B}\big(\mathcal{H}^{\frac{d+2k+1}{2}}(\Omega)\big)}\left\|\phi\circ\psi(f)-f\right\|_{L^{2}(\Omega)}\gtrsim N_{\bm{b}}^{-\frac{1}{2}-\frac{2k+1}{2d}},$$ where the infimum is taken over all $\psi:\mathbb{B}\big(\mathcal{H}^{\frac{d+2k+1}{2}}(\Omega)\big)\to\{0,1\}^{N_{\bm{b}}}$ and $\phi:\{0,1\}^{N_{\bm{b}}}\to L^{2}(\Omega)$.
```

> [!notation]
> - $q$ — the order of the linearized shallow network; the source writes it `k`.
> - $\tau$ — the number of bits per free outer coefficient.

## Proof

Corollary 6 of [[mao2026neural]], from Theorem 8: the number of parameters $p$ bounds the bit rate as $(N_{\mathrm{bits}}/\log N_{\mathrm{bits}})^{-1/2-(2q+1)/(2d)}$, with the corresponding lower bound from Proposition 2 and Theorem 1. The source's proof chooses $\tau$ of order $\log p$.

## Remarks

- The linearized shallow network has fixed quasi-uniform inner parameters and only its outer coefficients are optimized and stored; the source states an upper bound with $(N_{\mathrm{bits}}/\log N_{\mathrm{bits}})^{-1/2-(2q+1)/(2d)}$ and a lower bound $N_{\mathrm{bits}}^{-1/2-(2q+1)/(2d)}$, matching up to a logarithmic factor.
- Unlike the deep bit result [[Binary encoding of deep ReLU networks gives a bit rate Nbits to the minus 2s over 3d]], the shallow upper bound has the same exponent as its lower bound, up to a logarithmic factor; the two classes have different Sobolev orders in their statements.
