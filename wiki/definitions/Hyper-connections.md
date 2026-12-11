---
type: definition
kind: object
family: connection
summary: "A residual connection widened to several residual streams, which one matrix of learned weights per block reads, writes and mixes, in place of one fixed sum."
axis: architecture
source: "[[zhu2024hyper]]"
locator: "Section 2.1, Eqs. (1)-(7); Section 2.2, Eqs. (8)-(13); Section 2.3, Eq. (14)"
variant-of: "[[Residual connection]]"
topology: hyper-connection
streams:
mixing: learned
constraint: "Only the top-left entry of the matrix is fixed, at zero; the connection weights are trained freely, or predicted from the input in the dynamic variant."
review: draft
---

A **hyper-connection** is a [[Residual connection|residual connection]] widened to $N$ residual streams: the input of each block is a weighted sum of the streams, the output of the block is written back into every stream with a weight of its own, and the streams are mixed among themselves, all with one matrix of weights for the block. With $Z_{l-1}\in\mathbb{R}^{m\times N}$ the hyper hidden matrix entering block $l$, whose $N$ columns are the streams, $g_l$ the block — a self-attention layer or a feed-forward network, with its normalization — and $a_l,\beta_l\in\mathbb{R}^N$ and $A_l\in\mathbb{R}^{N\times N}$ the entries of the hyper-connection matrix of the block,

$$Z_l = g_l\bigl(Z_{l-1} a_l\bigr)\, \beta_l^\top + Z_{l-1} A_l ,$$

where $N$ is the **expansion rate**. The vector $a_l$ reads the streams into the input of the block, $\beta_l$ writes the output of the block back to them, and $A_l$ carries the streams into the next layer, so that $\beta_l$ and the diagonal of $A_l$ are the **depth-connections**, which generalize the weights of a residual connection, and $a_l$ together with $A_l$ are the **width-connections**, which carry and exchange information between the streams at the same depth. The first matrix $Z_0$ has the input of the network in all $N$ columns, and the sum of the columns of the last $Z_L$ is the hidden vector that a final normalization and output layer turn into the output of the network. The entries are trained, and in **dynamic hyper-connections** a part predicted from $Z_{l-1}$ is added to them, by a linear map of the normalized matrix, a $\tanh$ and a learned scale. With $N=1$ the matrix is $2\times 2$ and the Pre-Norm residual connection is the case $a_l=\beta_l=A_l=1$; the matrix is initialized so that every block starts as that connection, with $\beta_l$ all ones, $A_l$ the identity and $a_l$ a one-hot vector that selects the stream $l \bmod N$.

```quote
Consider the hidden vector $\mathbf{h}^{k-1}\in\mathbb{R}^{d}$ (or $\mathbf{h}^{k-1}\in\mathbb{R}^{d\times 1}$) as the input to the $k$-th layer, with the initial input $\mathbf{h}^{0}$ to the network. Initially, $\mathbf{h}^{0}\in\mathbb{R}^{d}$ is replicated $n$ times to form the initial hyper hidden matrix
$\mathbf{H}^{0}=\begin{pmatrix}\mathbf{h}^{0}&\mathbf{h}^{0}&\dots&\mathbf{h}^{0}\end{pmatrix}^{\intercal}\in\mathbb{R}^{n\times d}$. Here,
$n$ is the expansion rate.
For the $k$-th layer, the input consists of the hyper hidden matrix from the previous layer $\mathbf{H}^{k-1}=\begin{pmatrix}\mathbf{h}^{k-1}_{1}&\mathbf{h}^{k-1}_{2}&\dots&\mathbf{h}^{k-1}_{n}\end{pmatrix}^{\intercal}\in\mathbb{R}^{n\times d}$. Finally, we sum the last hyper hidden matrix row-wise to obtain the required hidden vector, which is then passed through a final projector to produce the final output of the network (i.e., a normalization layer and an unembedding layer in transformers). To simplify the notation in subsequent analysis, we omit the layer index and simply denote the hyper-hidden matrix as $\mathbf{H}=\begin{pmatrix}\mathbf{h}_{1}&\mathbf{h}_{2}&\dots&\mathbf{h}_{n}\end{pmatrix}^{\intercal}$.

The hyper-connections (HC) can be represented by a matrix $\mathcal{HC}$, where each element defines the connection weight. The matrix is structured as follows:

$$\mathcal{HC}=\begin{pmatrix}\mathbf{0}_{1\times 1}&\mathbf{B}\\
\mathbf{A_{m}}&\mathbf{A_{r}}\end{pmatrix}=\begin{pmatrix}0&\beta_{1}&\beta_{2}&\cdots&\beta_{n}\\
\alpha_{1,0}&\alpha_{1,1}&\alpha_{1,2}&\cdots&\alpha_{1,n}\\
\alpha_{2,0}&\alpha_{2,1}&\alpha_{2,2}&\cdots&\alpha_{2,n}\\
\vdots&\vdots&\vdots&\ddots&\vdots\\
\alpha_{n,0}&\alpha_{n,1}&\alpha_{n,2}&\cdots&\alpha_{n,n}\end{pmatrix}\in\mathbb{R}^{(n+1)\times(n+1)}.$$

(1)

Consider a network layer $\mathcal{T}$, it integrates self-attention layers and feed-forward networks within transformers. The output of the HC, denoted by $\mathbf{\hat{H}}$, can be simply formulated as follows:

$$\mathbf{\hat{H}}=\mathcal{HC}(\mathcal{T},\mathbf{H})\\
=\mathbf{B}^{\intercal}\mathcal{T}(\mathbf{H}^{\intercal}\mathbf{A_{m}})^{\intercal}+\mathbf{A_{r}}^{\intercal}\mathbf{H}.$$
```

> [!notation]
> - $N$ — the expansion rate: the number of residual streams that a hyper-connection carries.
> - $Z_l$ — the hyper hidden matrix after block $l$, which enters block $l+1$, in $\mathbb{R}^{m\times N}$: its $N$ columns are the streams; $Z_0$ is the input of the network.
> - $g_l$ — the transformation applied by block $l$: a self-attention layer or a feed-forward network, with its normalization.
> - $a_l$ — the weights with which block $l$ reads the streams into its input.
> - $\beta_l$ — the weights with which the output of block $l$ is written back to each stream.
> - $A_l$ — the weights with which the streams of block $l$ are carried into the next layer and mixed among themselves.

## Remarks

- The source writes the layer index as `k`, the expansion rate as `n`, the hyper hidden matrix as `\mathbf{H}`, the block as `\mathcal{T}`, the read weights as `\mathbf{A_{m}}`, the write weights as `\mathbf{B}` and the stream-mixing weights as `\mathbf{A_{r}}`; here they are $l$, $N$, $Z$, $g_l$, $a_l$, $\beta_l$ and $A_l$, because $n$ is the number of training examples, $k$ is a further index and $H$ is the Hessian in this wiki's notation.
- The paper writes the entries of the matrix as `\alpha_{i,j}` and `\beta_j`, with the read weights in the first column and the write weights in the first row (Eq. (1)). The number of streams is the expansion rate $N$, which the source leaves as a parameter of the method; its experiments use $N=2$, $4$ and $8$, and it reports that $N=1$ does worse than a residual connection (Section 4.1, Table 1; Appendix F).
- A static hyper-connection keeps its matrix fixed after training; a dynamic one adds a part predicted from the input, and the source reports that the dynamic variant does better at $N=4$ (Section 2.2; Section 4.1, Table 2).
- The extra parameters are $N(N+2)$ per matrix for the static form, with two matrices per layer, and $m(N+2)+N(N+2)+2$ plus the parameters of the normalization for the dynamic form: $394{,}048$ extra parameters for OLMo-1B-DHC$\times$4, $0.03349\%$ of the total (Appendix B, Eqs. (21)-(26), Table 7).
