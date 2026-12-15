---
type: result
summary: Every binary encoding into N_bits bits whose decoder outputs functions on the cube has worst-case L2 error at least a constant times N_bits^{-s/d} over the unit ball of an L2 Sobolev space of order s.
rigor: proved
kind: corollary
provenance: published
source: "[[mao2026neural]]"
locator: "Corollary 8 and Proposition 2"
assumes: ["[[Target in the unit ball of an L2 Sobolev space]]"]
independent-of: [data, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
uses: ["[[Dyadic entropy number]]", "[[L2 Sobolev space]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $s\ge1$ and $d\ge1$ be fixed and let $\mathcal{U}$ be the unit ball of the [[L2 Sobolev space]] $\mathcal{W}^{s,2}([0,1]^{d})$. For every number of bits $q$ and every encoder $\psi:\mathcal{U}\to\{0,1\}^{q}$ and decoder $\Gamma:\{0,1\}^{q}\to L^{2}([0,1]^{d})$,

$$\inf_{\psi,\Gamma}\sup_{f\in\mathcal{U}}\lVert\Gamma(\psi(f))-f\rVert_{L^{2}([0,1]^{d})}\gtrsim q^{-s/d},$$

so no method that represents targets by $q$ bits can approximate the whole Sobolev unit ball to accuracy better than order $q^{-s/d}$.

```quote
and the corresponding lower bound is $$\inf\limits_{\psi,\phi}\sup\limits_{f\in\mathbb{B}(\mathcal{H}^{r}(\Omega))}\left\|\phi\circ\psi(f)-f\right\|_{L^{2}(\Omega)}\gtrsim N_{\bm{b}}^{-\frac{r}{d}},$$ where the infimum is taken over all $\psi:\mathbb{B}(\mathcal{H}^{r}(\Omega))\to\{0,1\}^{N_{\bm{b}}}$ and $\phi:\{0,1\}^{N_{\bm{b}}}\to L^{2}(\Omega)$.
```

> [!notation]
> - $\mathcal{U}$ — the unit ball of the $L_2$ Sobolev space of order $s$ on the unit cube.
> - $q$ — the number of binary bits of the encoding.
> - $\psi$ — the encoder from targets to binary strings.
> - $\Gamma$ — the decoder from binary strings to functions in $L^2([0,1]^{d})$.

## Proof

Corollary 8 of [[mao2026neural]]: the lower bound combines Proposition 2, which identifies the infimal worst-case error over bit encodings with the [[Dyadic entropy number]], and Theorem 1 (Birman–Solomyak), which estimates that entropy number for the Sobolev unit ball as $q^{-s/d}$.

## Remarks

- The bound is information-theoretic and mentions no architecture, algorithm or data distribution: it holds for every method that outputs a function from a fixed number of bits.
- Compared with the deep-network bit upper bound [[Binary encoding of deep ReLU networks gives a bit rate Nbits to the minus 2s over 3d]], the lower bound leaves a gap between exponent $2s/(3d)$ and $s/d$ in the error.
