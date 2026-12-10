---
type: definition
kind: object
summary: The rotary position embedding rotates each pair of coordinates of a query or a key by an angle proportional to its position, so the attention score depends on the relative distance between two positions.
source: "[[chen2023extending]]"
locator: "Section 2.1, Eq. (1)"
about: ["[[Positional encoding]]"]
review: draft
---

Let $\mathbf{w} \in \mathbb{R}^{d_{\text{head}}}$ be a query or a key vector of one attention head and $\mathrm{pos}$ its position index. The **rotary position embedding** at position $\mathrm{pos}$ is the complex vector

$$\mathrm{RoPE}(\mathbf{w}, \mathrm{pos}) = \bigl[(w_0 + \mathrm{i} w_1)\,\mathrm{e}^{\mathrm{i}\,\mathrm{pos}\,\omega_0},\; (w_2 + \mathrm{i} w_3)\,\mathrm{e}^{\mathrm{i}\,\mathrm{pos}\,\omega_1},\; \ldots,\; (w_{d_{\text{head}}-2} + \mathrm{i} w_{d_{\text{head}}-1})\,\mathrm{e}^{\mathrm{i}\,\mathrm{pos}\,\omega_{d_{\text{head}}/2-1}}\bigr],$$

where $\omega_j = c^{-2j/d_{\text{head}}}$ and $c$ is the rotary base, $10000$ in the original form. The position index runs over the sequence, from $0$ to its length; in the quoted passage the source bounds it by $m\in[0,c)$, where its $c$ is the context length and not the rotary base. The embedding is applied to the query and to the key of every head before the dot product, so that the self-attention score is the real part of the inner product $\mathrm{Re}\,\langle \mathrm{RoPE}(\mathbf{q}, \mathrm{pos}_{\mathrm{q}}), \mathrm{RoPE}(\mathbf{k}, \mathrm{pos}_{\mathrm{k}})\rangle$, which depends on the positions only through the relative distance $\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}$. Unlike the [[Sinusoidal positional encoding|sinusoidal encoding]], which is added to the token embedding, the rotary embedding acts on the queries and keys inside every attention layer and adds no parameter.

> [!notation]
> - $\mathrm{RoPE}(\mathbf{w}, \mathrm{pos})$ — the rotary position embedding of the vector $\mathbf{w}$ at position $\mathrm{pos}$; the components of the complex vector, $\mathrm{RoPE}(\mathbf{w}, \mathrm{pos})_t$.
> - $\mathrm{pos}$ — the position of a token in the sequence, from $0$ onwards.
> - $\mathrm{pos}_{\mathrm{q}}$ — the position of the query of one attention head.
> - $\mathrm{pos}_{\mathrm{k}}$ — the position of the key of one attention head.
> - $\mathbf{w}$ — a query or a key vector of one attention head, in $\mathbb{R}^{d_{\text{head}}}$; its coordinates indexed by $t$.
> - $\mathbf{q}$ — the query vector of one attention head.
> - $\mathbf{k}$ — the key vector of one attention head.
> - $\omega_j$ — the $j$-th rotary angle, $\omega_j = c^{-2j/d_{\text{head}}}$.
> - $c$ — the rotary base, the constant of the angles, $10000$ in the original form.
> - $\mathrm{Re}$ — the real part of a complex number.

```quote
Transformer models require explicit positional information to be injected, typically in the form of positional encodings, to represent the order of inputs. [...] Given a position index $m\in[0,c)$ and an embedding vector $\mathbf{x}:=[x_{0},x_{1},\ldots,x_{d-1}]^{\top}$, where $d$ is the dimension of the attention head, RoPE defines a vector-valued complex function $\mathbf{f}(\mathbf{x},m)$ as follows [...] where $\mathrm{i}:=\sqrt{-1}$ is the imaginary unit and $\theta_{j}=10000^{-2j/d}$.
```

## Remarks

- The definition is quoted from [[chen2023extending]], which describes it as the encoding of the LLaMA model and cites Su et al. (2021) for it; the original paper of Su et al. is not cited here, because its arXiv record could not be opened (see the pull request description). In the quote the source bounds the position index by $m\in[0,c)$ with $c$ the context length; this note writes the rotary base $c$ separately, and the two are not the same quantity. The position index of the embedding is this note's $\mathrm{pos}$, which runs from $0$ to the length of the sequence.
- The angle of each pair of coordinates decays geometrically with the pair index, so the low-index pairs rotate fast and the high-index pairs slowly; [[liu2023scaling]] counts how many pairs complete a full period within the training length and reads the rest as the cause of the extrapolation failure.
- The embedding is relative: the score depends on the positions only through $\mathrm{pos}_{\mathrm{q}} - \mathrm{pos}_{\mathrm{k}}$. A bias that depends on the absolute position, as the sinusoidal encoding gives through its sum, is not part of it; [[li2023functional]]'s FIRE and [[xiong2023effective]]'s adjusted base are two ways of adding back what it leaves out.
- The definition says nothing about what the model learns from the encoding: [[Trainable positional encodings make a constant-width transformer universal on compact domains]] is about trainable encodings added to the input, not about this one.