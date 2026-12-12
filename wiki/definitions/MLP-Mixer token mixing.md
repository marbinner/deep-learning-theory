---
type: definition
kind: object
family: token-mixer
summary: "A multilayer perceptron applied across the tokens of each channel."
aliases: [token-mixing MLP, Mixer token mixing, MLP-Mixer token mixer]
axis: architecture
source: "[[tolstikhin2021mlpmixer]]"
locator: "Sections 1 and 2, Eq. (1)"
mechanism: convolution
cost-in-length: linear
review: draft
---

The **MLP-Mixer token mixing** layer is the token mixer of [[tolstikhin2021mlpmixer|MLP-Mixer]]: on a table $V \in \mathbb{R}^{T \times c}$ whose row $i$ is the $c$-dimensional vector of token $i$, it acts on each column of $V$ — on the transpose of the input table — with one shared multilayer perceptron, and adds the result to the input as a residual. For the $i$-th column $V_{*,i}$, the source writes the layer as

$$U_{*,i} = V_{*,i} + W_2\, \varphi\bigl(W_1\, \mathrm{LayerNorm}(V)_{*,i}\bigr), \qquad i = 1, \dots, c,$$

where $\varphi$ is an element-wise nonlinearity (the GELU), $W_1 \in \mathbb{R}^{D \times T}$ and $W_2 \in \mathbb{R}^{T \times D}$ are the two fully-connected layers of the block, and $D$ is its hidden width, which the source chooses independently of the number of tokens $T$. The same MLP acts on every column: the parameters are tied across the channels, and because $D$ does not grow with $T$, the cost of the layer grows linearly in the number of tokens. The source reads the layer as a single-channel depth-wise convolution of a full receptive field with shared weights, and gives it no position embeddings, because the token-mixing MLPs are sensitive to the order of the input tokens.

> [!notation]
> - $T$ — the number of tokens the layer acts on, the number of rows of the input table $V$; the source writes `S` for the number of image patches, which is this $T$.
> - $c$ — the number of channels, the number of columns of $V$; the source writes `C` for the hidden dimension of a patch, which is this $c$.
> - $V$ — the input table, in $\mathbb{R}^{T \times c}$: row $i$ is the $c$-dimensional vector of token $i$, column $i$ the $T$-dimensional vector of channel $i$. The source writes `X` in bold; in this wiki `X` is the matrix of the training inputs, so the note writes the layer's input `V`.
> - $U$ — the output table of the token-mixing block, the input of the channel-mixing block that follows it; the source writes `U` in bold.
> - $W_1$, $W_2$ — the two fully-connected layers of the token-mixing block: $W_1 \in \mathbb{R}^{D \times T}$ and $W_2 \in \mathbb{R}^{T \times D}$. The source writes them in bold and indexes the weight matrices of both MLP blocks of a layer; this note gives the token-mixing block the indices 1 and 2.
> - $D$ — the hidden width of the token-mixing block, chosen independently of the number of tokens; the source writes `D_S`.
> - $G$ — the number of channels concatenated in the source's grouped variants of the token-mixing MLP (Appendix A.1); it is not a symbol of the layer this entry defines.
> - $\mathrm{LayerNorm}$ — the layer normalization of [[Layer normalization (definition)]], applied to each column of the input table before the two fully-connected layers.

```quote
The token-mixing MLPs allow communication between different spatial locations (tokens); they operate on each channel independently and take individual columns of the table as inputs. [...] The first one is the token-mixing MLP: it acts on columns of $\mathbf{X}$ (i.e. it is applied to a transposed input table $\mathbf{X}^{\top}$), maps $\mathbb{R}^{S}\mapsto\mathbb{R}^{S}$, and is shared across all columns. [...] Note that $D_{S}$ is selected independently of the number of input patches. Therefore, the computational complexity of the network is linear in the number of input patches, unlike ViT whose complexity is quadratic. [...] Unlike ViTs, Mixer does not use position embeddings because the token-mixing MLPs are sensitive to the order of the input tokens. [...] In the extreme case, our architecture can be seen as a very special CNN, which uses 1 $\times$ 1 convolutions for channel mixing, and single-channel depth-wise convolutions of a full receptive field and parameter sharing for token mixing.
```

## Remarks

- **What the source writes.** The source writes the number of tokens (patches) `S`, the channel dimension `C`, the input and output tables `X` and `U` in bold, the weight matrices `W_1` and `W_2` of the token-mixing block in bold, the hidden width `D_S` and the nonlinearity `σ`. This note writes the number of tokens `T` and the channels `c`, because `S` is the training sample in this wiki, and it writes the activation `φ`, because `σ` is a standard deviation here. It keeps the letters `U`, `W_1`, `W_2` and `D_S`, reading `D_S` as `D`, and it writes the layer's input `V` because the wiki reserves `X` for the matrix of training inputs.
- **The layer inside the architecture.** Each Mixer layer holds this token-mixing block and a channel-mixing block, a multilayer perceptron applied across the rows of $V$, interleaved with residual connections and layer normalization (Section 2). The entry defines the token-mixing block, not the layer around it.
- **Parameter tying across channels.** The same token-mixing MLP is applied to every column of $V$ (Section 2). The tying keeps the architecture from growing too fast when the hidden dimension $c$ or the sequence length $T$ grows, and saves memory (Section 2); untying the parameters would multiply the number of parameters by $c$ (Appendix A.1). The source ablates three variants in Appendix A.1: untied parameters give "no noticeable improvements"; reshaping the input of the token-mixing MLP by concatenating $G$ neighbouring columns of $V$ improves linear 5-shot top-1 accuracy on ImageNet by less than 1–2%; replacing the reshaping with $G$ learned projections gives $G$ views per token and improves top-5 ImageNet accuracy by 3–4% for Mixer-S/32, with no improvement for the larger scales.
- **`mechanism` is `convolution`.** The source says that its architecture "can be seen as a very special CNN, which uses 1 × 1 convolutions for channel mixing, and single-channel depth-wise convolutions of a full receptive field and parameter sharing for token mixing" (Section 1), and the Related Work section reads the token-mixing MLPs as dense matrix multiplications applied across all spatial locations, related to sparse convolutions (Section 4). The source reads the layer as a single-channel depth-wise convolution of a full receptive field with parameter sharing (Section 1); the literal computation is a shared MLP on each column.
- **No position embeddings.** Mixer uses none, because the token-mixing MLPs are sensitive to the order of the input tokens (Section 2).
- **Left empty.** `state` and `key-value-sharing` are left out: the layer is a feed-forward classifier component with no autoregressive generation, so it keeps nothing of the past when it generates, and it has no keys and no values, so the source states nothing that `key-value-sharing` records.