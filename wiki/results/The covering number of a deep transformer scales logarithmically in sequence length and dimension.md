---
type: result
summary: For a bounded-norm, layer-normalized L-layer transformer, the log covering number of the scalar-output class on n sequences of length T is at most a depth-dependent constant over epsilon squared times log(d n T).
rigor: proved
kind: theorem
provenance: published
source: "[[edelman2022inductive]]"
locator: "Theorem 4.7"
assumes: ["[[Token embeddings have bounded norm]]", "[[Activation is Lipschitz and vanishes at zero]]", "[[Transformer block weights have bounded norms]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Generalization bounds for transformers]]"]
uses: ["[[Covering number of a function class on a sample]]"]
quantity: ["[[Covering number of a function class on a sample]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Let the Transformer have $L$ layers and satisfy the layer-normalization and norm conditions of [[Transformer block weights have bounded norms]], with spectral bound $\varsigma$, $(2,1)$ bound $\chi$ and readout norm bound $\omega$. Let its activation $\varphi$ be $\kappa$-Lipschitz and vanish at zero ([[Activation is Lipschitz and vanishes at zero]]), and let every token embedding have norm at most $\varrho$ ([[Token embeddings have bounded norm]]). Let $\mathcal F^{(L)}_{\mathrm{scalar}}$ be the class of scalar outputs obtained by applying the readout vector to the token at the [CLS] position after the $L$ layers. Then for every $\varepsilon>0$ and every $n$ input sequences $\xi^{(1)},\dots,\xi^{(n)}$ of length $T$ with tokens of norm at most $\varrho$,

$$\log\mathcal N_\infty(\mathcal F^{(L)}_{\mathrm{scalar}};\varepsilon;\xi^{(1)},\dots,\xi^{(n)})\lesssim\frac{(\varsigma\kappa)^{O(L)}\varrho^2\omega^2\chi^2}{\varepsilon^2}\log(dnT),$$

where $\lesssim$ hides constants and logarithmic factors in the norms and dimensions but not the displayed dependence on $n$ and $T$.

```quote
#### Theorem 4.7 (Theorem A.17 (simplified)) .

Suppose $\forall i\in[m],\left\|X^{(i)}\right\|_{2,\infty}\leq B_{X}$, then we have

$\displaystyle\log\mathcal{N}_{\infty}$
$\displaystyle(\mathcal{F}_{\mathsf{tf{\text{-}}block}}^{(L)};\varepsilon;X^{(1)},\dots,X^{(m)})\lesssim(C_{2}L_{\sigma})^{O(L)}\cdot\frac{B_{X}^{2}B^{2}_{w}C_{2,1}^{2}}{{\varepsilon}^{2}}\cdot\log(dmT).$

Note that the dependence on $d$ and $T$ is only logarithmic even for deeper networks. The dependence on $(2,1)$-norms of the weight matrices is quadratic. As long as the spectral norms of the matrices are bounded by $1$ and $\sigma$ is 1-Lipschitz (which holds for sigmoids and ReLUs), the exponential dependence on $L$ can be avoided.
```

> [!notation]
> - $\mathcal F^{(L)}_{\mathrm{scalar}}$ — the scalar-output function class of an $L$-layer transformer block with the stated bounded readout vector.

## Proof

The source's Theorem A.17 in Appendix A.7, of which Theorem 4.7 is the simplified statement. Its proof proceeds layer by layer: each layer's query-key, value and output maps are covered using the covering bounds for bounded linear maps, layer normalization projects every token representation to the unit ball so the token norms stay bounded, and the covers are composed through the layers; the scalar readout multiplies the final approximation error by a factor controlled by the readout norm.

## Remarks

- The main text prints the class in Theorem 4.7 as the transformer block class, but the right-hand side contains the readout norm bound and Appendix Theorem A.17, which the heading calls the simplified version, states the result for the scalar-output class obtained by applying the linear readout to the [CLS] token. This note follows Appendix Theorem A.17 and states the scalar-output class.
- The source notes that the dependence on the embedding dimension $d$ and the context length $T$ is only logarithmic even for deep networks, and that the dependence on the $(2,1)$ norms of the weight matrices is quadratic; if the spectral norms are bounded by one and the activation is $1$-Lipschitz, the exponential dependence on $L$ can be avoided (Section 4.3).
- The sample size $n$ and context length $T$ appear only through their product inside a logarithm; the depth $L$ and the norm bounds enter the leading constant. [[A multi-layer transformer has a covering number independent of sequence length]] removes even the logarithmic dependence on $n$ and $T$ by using covering bounds for bounded linear maps that do not depend on the sample count.
