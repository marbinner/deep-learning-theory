---
type: definition
kind: object
summary: "The Zariski closure of the set of output matrices a ReLU network can produce on a fixed dataset within one activation pattern."
source: "[[alexandr2025constraining]]"
locator: "Definition 8"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $X = (x_1,\ldots,x_n)$ be a fixed dataset of $n$ inputs in $\mathbb{R}^d$, let the network be a [[Bias-free fully connected ReLU network|bias-free fully connected ReLU network]] of depth $L$ with widths $m_0=d,\ldots,m_L$, and fix an activation pattern $\mathbf{A}$ that records which hidden units are active on each input and layer. The network map within that pattern is the polynomial map

$$\psi_X^{\mathbf{A}}\colon \mathbb{R}^p \to \mathbb{R}^{n \times m_L}, \qquad \theta \mapsto \bigl(f(x_1;\theta),\ldots,f(x_n;\theta)\bigr),$$

whose coordinates are the outputs on the $n$ data points. The **ReLU output variety** is the Zariski closure of its image in $\mathbb{C}^{n\times m_L}$,

$$\mathcal{Z}_X^{\mathbf{A}} = \overline{\psi_X^{\mathbf{A}}(\mathbb{R}^p)}.$$

It is defined by an ideal $\mathcal{I}_X^{\mathbf{A}}$ of polynomial equations in the output coordinates.

```quote
#### Definition 8 .

Given a fixed input dataset $X$ and activation pattern $\mathbf{A}$, the ReLU output variety, denoted $V_{X}^{\mathbf{A}}$, is defined as the Zariski closure of the image of $\varphi_{X}^{\mathbf{A}}$, that is, $V_{X}^{\mathbf{A}}:=\overline{\operatorname{im}\varphi_{X}^{\mathbf{A}}}$.
```

> [!notation]
> - $\mathbf{A}$ — the activation pattern recording which hidden units are active on each input and layer.
> - $\psi_X^{\mathbf{A}}$ — the polynomial parameter-to-output map at the fixed pattern.
> - $\mathcal{Z}_X^{\mathbf{A}}$ — the ReLU output variety at the fixed pattern and dataset.
> - $\mathcal{I}_X^{\mathbf{A}}$ — the ideal of polynomial equations defining the output variety.

## Remarks

- The source writes the parameter-to-output map as `\varphi_X^{\mathbf{A}}` and the variety as `V_X^{\mathbf{A}}`; this page writes $\psi_X^{\mathbf{A}}$ and $\mathcal{Z}_X^{\mathbf{A}}$ so that $\varphi$ stays the activation function and $\mathcal{V}$ stays the variance term of a risk.
- The source works with the data matrix whose columns are the inputs and outputs in $\mathbb{R}^{m_L\times n}$; this page transposes the convention to match the wiki's data matrix $X\in\mathbb{R}^{n\times d}$ and writes outputs in $\mathbb{R}^{n\times m_L}$.
- The variety is the closure of one activation pattern's image. For a full network, the outputs are the union over the finitely many activation patterns realized by parameters, so each pattern gives one algebraic piece (Section 3 of the source).

> [!notation]
> - $\mathbb{C}$ — the complex numbers.
