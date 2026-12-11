---
type: definition
kind: object
family: positional-encoding
summary: "A rotary position embedding that multiplies the rotation of each pair of coordinates of a query or a key by an exponential decay in the position, stronger for the pairs with a large angle."
axis: architecture
source: "[[sun2023length]]"
locator: "Section 3.2, Eqs. (9) and (10)"
scheme: rotary
learned: no
applied-to: queries-and-keys
variant-of: "[[RoPE]]"
about: ["[[Positional encoding]]"]
review: draft
---

**Extrapolatable Position Embedding (xPos)** is a [[RoPE|rotary position embedding]] that multiplies the rotation of each pair of coordinates of a query or a key by an exponential decay in the position, which is stronger for the pairs whose angle is large. Let $\mathbf{w} \in \mathbb{R}^{d_{\text{head}}}$ be the query or the key of one attention head, where $d_{\text{head}}$ is even, and $\mathrm{pos}$ its position in the sequence. For each $j$ from $0$ to $d_{\text{head}}/2 - 1$ the pair of coordinates $(\mathbf{w}_{2j+1}, \mathbf{w}_{2j+2})$ is rotated by the angle $\mathrm{pos}\,\omega_j$ and scaled by $\zeta_j^{\mathrm{pos}}$ for a query and by $\zeta_j^{-\mathrm{pos}}$ for a key:

$$\begin{pmatrix} \mathbf{w}'_{2j+1} \\ \mathbf{w}'_{2j+2} \end{pmatrix} = \zeta_j^{\mathrm{pos}} \begin{pmatrix} \cos(\mathrm{pos}\,\omega_j) & -\sin(\mathrm{pos}\,\omega_j) \\ \sin(\mathrm{pos}\,\omega_j) & \cos(\mathrm{pos}\,\omega_j) \end{pmatrix} \begin{pmatrix} \mathbf{w}_{2j+1} \\ \mathbf{w}_{2j+2} \end{pmatrix},$$

where $\omega_j = c^{-2j/d_{\text{head}}}$ with the rotary base $c = 10000$, $\zeta_j = (j/(d_{\text{head}}/2) + \gamma)/(1 + \gamma)$ lies in $[0, 1]$, and $\gamma$ is a constant fixed by hand. The formula is the one for a query; a key is scaled by $\zeta_j^{-\mathrm{pos}}$ instead. The decay is therefore strongest for small $j$, whose angle $\omega_j$ is largest, and the pairs with a large $j$ keep a factor near one. The paper's complex form reduces to the rotary embedding of [[RoPE]] when its decay exponent is zero, that is when there is no decay at all; the factors of Eq. (9) that xPos uses are below one for every $j < d_{\text{head}}/2$ (Section 3.2). The encoding is applied to the queries and keys before their inner product and not to the values; for a query at $\mathrm{pos}_{\mathrm{q}}$ and a key at $\mathrm{pos}_{\mathrm{k}}$ the two scaling factors multiply to $\zeta_j^{\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}}$, so the score depends on the positions only through their difference, as in [[RoPE]]. The paper sets the factors by hand because a numerical optimization of them depended on its initial value, and it reports that the curve of the expected attention score is almost stable at long relative distances after the decay is added (Section 3.2).

> [!notation]
> - $\zeta_j$ — the decay factor of the $j$-th pair of coordinates, $\zeta_j^{\mathrm{pos}}$ at position $\mathrm{pos}$.
> - $\gamma$ — the constant that sets the decay factors by hand in $\zeta_j = (j/(d_{\text{head}}/2) + \gamma)/(1 + \gamma)$.

```quote
Considering all the properties above, we propose Extrapolatable Position Embedding (xPos), which is a universal-good design for Transformers. Based on RoPE’s design, we propose attention resolution as a metric to measure position monotonicity accurately. Then, we generalize its mathematical form, where an exponential decay is added to the rotation matrix. [...] Obviously, the oscillation mainly comes from large $\theta_{i}$. Manually setting $\zeta$ can achieve this goal: [...] where $\widetilde{\zeta_{i}}$ becomes smaller when $\theta_{i}$ is larger. In this way, we punish the oscillation of unstable dimensions and keep the distribution of stable ones.
```

## Remarks

- The paper writes the angles as `\theta_i = 10000^{-2i/d}`, with `d` the dimension of a query or a key, and the decay factors as `\widetilde{\zeta_i} = (i/(d/2)+\gamma)/(1+\gamma)`; this note applies the construction to one attention head of dimension $d_{\text{head}}$ and writes the angles as $\omega_j$, as [[RoPE]] does. The paper does not give the value of $\gamma$ and says only that it is set by hand.
- The paper states the encoding in complex form as well, with a real part of the exponent that gives the decay and an imaginary part that gives the rotation; when the real part is zero the form is that of the rotary embedding (Eqs. (5)-(7)). Eq. (6) writes the key with the conjugate angle and the inverse decay, while Eq. (10) and Algorithm 1 rotate a key by the same angle as a query and scale it by the inverse decay; this note follows Eq. (10) and Algorithm 1.
- xPos is one of the two designs of the paper's Length-Extrapolatable Transformer; the other, blockwise causal attention at inference, is no part of the encoding. How far the encoding extends the length at which a language model keeps improving its perplexity is measured by the paper on arXiv documents up to 4096 tokens, and [[xiong2023effective]] report no substantial gain from the xPos variant once the rotary base is adjusted.
