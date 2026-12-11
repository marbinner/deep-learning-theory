---
type: definition
kind: object
family: positional-encoding
summary: The rotary position embedding rotates each pair of coordinates of a query or a key by an angle proportional to its position, so the attention score depends on the relative distance between the two.
aliases: [Rotary position embedding]
axis: architecture
source: "[[su2024roformer]]"
locator: "Section 3.2, Eqs. (14)-(16)"
scheme: rotary
learned: no
applied-to: queries-and-keys
about: ["[[Positional encoding]]"]
review: draft
---

Let $\mathbf{w} \in \mathbb{R}^{d_{\text{head}}}$ be the query or the key of one attention head, where $d_{\text{head}}$ is even, and $\mathrm{pos}$ its position in the sequence. The **rotary position embedding** rotates each pair of coordinates of $\mathbf{w}$ by an angle proportional to $\mathrm{pos}$:

$$\mathrm{RoPE}(\mathbf{w}, \mathrm{pos}) = \begin{pmatrix} \cos(\mathrm{pos}\,\omega_0) & -\sin(\mathrm{pos}\,\omega_0) & 0 & 0 & \cdots & 0 & 0 \\ \sin(\mathrm{pos}\,\omega_0) & \cos(\mathrm{pos}\,\omega_0) & 0 & 0 & \cdots & 0 & 0 \\ 0 & 0 & \cos(\mathrm{pos}\,\omega_1) & -\sin(\mathrm{pos}\,\omega_1) & \cdots & 0 & 0 \\ 0 & 0 & \sin(\mathrm{pos}\,\omega_1) & \cos(\mathrm{pos}\,\omega_1) & \cdots & 0 & 0 \\ \vdots & \vdots & \vdots & \vdots & \ddots & \vdots & \vdots \\ 0 & 0 & 0 & 0 & \cdots & \cos(\mathrm{pos}\,\omega_{d_{\text{head}}/2-1}) & -\sin(\mathrm{pos}\,\omega_{d_{\text{head}}/2-1}) \\ 0 & 0 & 0 & 0 & \cdots & \sin(\mathrm{pos}\,\omega_{d_{\text{head}}/2-1}) & \cos(\mathrm{pos}\,\omega_{d_{\text{head}}/2-1}) \end{pmatrix} \mathbf{w},$$

where $\omega_j = c^{-2j/d_{\text{head}}}$ and $c$ is the rotary base, $10000$ in the original form. The angles are pre-defined constants, not trained vectors, and the original model takes $c = 10000$. The embedding is applied to the query and to the key before their inner product, and it leaves the norm of each vector unchanged, so it can also be carried into linear attention. Because the matrix is orthogonal, the score between an encoded query at position $\mathrm{pos}_{\mathrm{q}}$ and an encoded key at position $\mathrm{pos}_{\mathrm{k}}$ depends on the positions only through the relative distance $\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}$.

> [!notation]
> - $\mathrm{RoPE}(\mathbf{w}, \mathrm{pos})$ — the rotary position embedding of the vector $\mathbf{w}$ at position $\mathrm{pos}$.
> - $\mathrm{pos}$ — the position of a token in the sequence, from $0$ onwards.
> - $\mathrm{pos}_{\mathrm{q}}$ — the position of the query of one attention head.
> - $\mathrm{pos}_{\mathrm{k}}$ — the position of the key of one attention head.
> - $\mathbf{w}$ — a query or a key vector of one attention head, in $\mathbb{R}^{d_{\text{head}}}$.
> - $\omega_j$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$.
> - $c$ — the rotary base, the constant of the angles, $10000$ in the original form.

```quote
In order to generalize our results in 2D to any ${\boldsymbol{x}}_{i}\in\mathbb{R}^{d}$ where $d$ is even, we divide the d-dimension space into $d/2$ sub-spaces and combine them in the merit of the linearity of the inner product, turning $f_{\{q,k\}}$ into: [...] is the rotary matrix with pre-defined parameters $\Theta=\{\theta_{i}=10000^{-2(i-1)/d},i\in[1,2,...,d/2]\}$. [...] Applying our RoPE to self-attention in Equation 2, we obtain: [...] where ${\boldsymbol{R}}^{d}_{\Theta,n-m}=({\boldsymbol{R}}^{d}_{\Theta,m})^{\intercal}{\boldsymbol{R}}^{d}_{\Theta,n}$. Note that ${\boldsymbol{R}}^{d}_{\Theta}$ is an orthogonal matrix, which ensures stability during the process of encoding position information.
```

## Remarks

- The embedding encodes the absolute position of a token, through the angle $\mathrm{pos}\,\omega_j$, and the score depends on the positions only through their difference; the source derives it from the requirement that the inner product of a query and a key be a function of the two word embeddings and their relative position (Section 3.1, Eq. (11)).
- The definition fixes the encoding, not what a model learns from it. How far a model trained with it reads sequences longer than those it was trained on, and what the rotary base does to that, are the subjects that the article [[Positional encoding]] collects; the condition that the base is fixed during training is [[Rotary position encoding with a fixed rotary base]].
- The source indexes the angles from one, `\theta_i = 10000^{-2(i-1)/d}` for `i` from `1` to `d/2`, and its `d` is the dimension of the word embedding and of the query or key; this note applies the construction to one attention head, of dimension $d_{\text{head}}$, and writes the same sequence zero-based as $\omega_j = c^{-2j/d_{\text{head}}}$.
- The source notes that the geometric sequence of angles, which it takes from the sinusoidal encoding, gives a long-term decay of the inner product as the relative distance grows (Sections 3.3 and 3.4.3, Figure 2). The argument bounds the inner product by a quantity it evaluates numerically, and is not a closed form.
