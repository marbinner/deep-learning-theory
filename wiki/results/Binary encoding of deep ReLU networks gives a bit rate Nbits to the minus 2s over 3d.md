---
type: result
summary: When each parameter of a deep ReLU network is stored in binary, the resulting encoding approximates every target in the L2 Sobolev unit ball of order s to error of order N_bits^{-2s/(3d)}.
rigor: proved
kind: corollary
provenance: published
source: "[[mao2026neural]]"
locator: "Corollary 8 and Lemma 1"
assumes: ["[[Target in the unit ball of an L2 Sobolev space]]", "[[Parameters of a network are encoded with binary bits]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $s\ge1$ and $d\ge1$ fix the [[Target in the unit ball of an L2 Sobolev space|target]], and let the parameters of the deep ReLU construction of [[Deep ReLU networks approximate a Sobolev target at rate p to the minus 2s over d]] be stored in binary with [[Parameters of a network are encoded with binary bits|$\tau$ bits per parameter]]. Then for every $N_{\mathrm{bits}}$ there is an encoder-decoder pair from $N_{\mathrm{bits}}$ bits to networks such that every target in the unit ball of $\mathcal{W}^{s,2}([0,1]^{d})$ is approximated in $L^{2}([0,1]^{d})$ to error at most a constant times

$$N_{\mathrm{bits}}^{-2s/(3d)}.$$

The precision needed grows polynomially with the number of parameters, because the reconstruction map from parameters to network output has Lipschitz constant of order $(L+1)(m+1)^{L+1}P^{L+1}$.

```quote
Let $N_{\bm{b}}\in\mathbb{N}$, the operator $T_{n}$ in Theorem 10 induces a binary bits approximation for functions in $\mathbb{B}(\mathcal{H}^{r}(\Omega))$ $$\{0,1\}^{N_{\bm{b}}}\mapsto T_{n}(f)^{[\tau]}$$ (4.19) such that $$\sup\limits_{f\in\mathbb{B}(\mathcal{H}^{r}(\Omega))}\left\|f-T_{n}(f)^{[\tau]}\right\|_{L^{2}(\Omega)}\lesssim N_{\bm{b}}^{-\frac{2r}{3d}},$$ and the corresponding lower bound is $$\inf\limits_{\psi,\phi}\sup\limits_{f\in\mathbb{B}(\mathcal{H}^{r}(\Omega))}\left\|\phi\circ\psi(f)-f\right\|_{L^{2}(\Omega)}\gtrsim N_{\bm{b}}^{-\frac{r}{d}},$$ where the infimum is taken over all $\psi:\mathbb{B}(\mathcal{H}^{r}(\Omega))\to\{0,1\}^{N_{\bm{b}}}$ and $\phi:\{0,1\}^{N_{\bm{b}}}\to L^{2}(\Omega)$. [...] By Proposition 3, taking some constant $C_{5}=C_{5}(d,r,W)$ such that $$\tau=C_{5}N^{2}\geq 2+\left\lceil\log_{2}\left(M\mathrm{Lip}(M,\tilde{S}_{N})_{L^{2}(\Omega)}N^{\frac{2r}{d}}\right)\right\rceil$$ and setting $T_{n}(f)^{[\tau]}=\tilde{S}_{N}(S_{N}(f)^{[\tau]})$, we have $$\left\|f-T_{n}(f)^{[\tau]}\right\|_{L^{2}(\Omega)}\lesssim N^{-\frac{2r}{d}}\lesssim N_{\bm{b}}^{-\frac{2r}{3d}},$$ where $N_{\bm{b}}=\tau N$ is the number of binary bits that represents $T_{n}(f)^{[\tau]}$.
```

> [!notation]
> - $C_{5}$ — the constant of the precision choice in the proof; the source writes it `C_5`.
> - $P$ — the bound on the parameters.

## Proof

Corollary 8 of [[mao2026neural]]: the source applies Proposition 3 with the Lipschitz constant of the reconstruction map from Lemma 1, which gives $\tau=C_{5}p^{2}$, and sets $N_{\mathrm{bits}}=\tau p$; then $p^{-2s/d}\lesssim (N_{\mathrm{bits}}/\tau)^{-2s/d}\lesssim N_{\mathrm{bits}}^{-2s/(3d)}$. The lower bound in the same corollary is stated separately as [[No binary encoding of a Sobolev unit ball beats Nbits to the minus s over d]].

## Remarks

- The source's Remark 2 says the parameter bound $P=2^{C_{4}L}$ is sufficient and not necessarily sharp, so the exponent $3$ in the denominator need not be optimal.
- The binary encoding quantizes the parameters only; the network evaluates the quantized parameters in exact arithmetic and does not round intermediate activations.
