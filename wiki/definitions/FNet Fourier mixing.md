---
type: definition
kind: object
family: token-mixer
aliases: [FNet, FNet token mixer]
summary: "The token mixer of FNet: a Transformer encoder layer's self-attention sublayer is replaced by an unparameterized 2D discrete Fourier transform, along the sequence and the hidden dimension, keeping its real part."
axis: architecture
source: "[[lee2021fnet]]"
locator: "Section 3.1, Eqs. (1)-(2); Section 3.2, Eq. (3)"
mechanism: linear-attention
cost-in-length: log-linear
review: draft
---

The **FNet Fourier mixing** layer is the token mixer with which [[lee2021fnet]] replaces the self-attention sublayer of each encoder layer of a Transformer. It acts on the embedding $e$ of a sequence of $T$ tokens of width $m$, whose rows $e_1, \dots, e_T$ are the token vectors, and returns the real part of the two-dimensional discrete Fourier transform (DFT) of that matrix,

$$\mathrm{FNet}(e) = \Re\bigl(\mathcal{F}_{\mathrm{seq}}(\mathcal{F}_{\mathrm{h}}(e))\bigr),$$

where $\mathcal{F}_{\mathrm{seq}}$ is a 1D DFT along the sequence dimension and $\mathcal{F}_{\mathrm{h}}$ a 1D DFT along the hidden dimension; the two commute, so their order is immaterial, and $\Re$ takes the real part entry by entry. One 1D DFT of a length-$N$ vector is the map of Eq. (1) of the source, whose entry $k$ is the sum over the entries of the vector against the twiddle factors $\mathrm{e}^{-2\pi \mathrm{i} nk / N}$, or equivalently multiplication by the DFT matrix $W$ of Eq. (2), whose entry in row $j$ and column $k$ is $\mathrm{e}^{-2\pi \mathrm{i} jk/N}/\sqrt{N}$. The layer has no learnable parameters: its map depends only on the lengths $T$ and $m$, the width of a token vector. Computed with the fast Fourier transform (FFT), one 1D DFT of a length-$N$ vector costs $O(N \log N)$ operations, so the layer mixes the tokens at log-linear cost in the sequence length.

> [!notation]
> - $T$ — the number of tokens in the sequence: the number of rows of the input matrix $e$ of the layer. The source writes `N` for the length of the sequence it transforms, which is this $T$ along the sequence dimension.
> - $e$ — the input of the layer: the embedding of the sequence, a matrix in $\mathbb{R}^{T \times m}$ whose row $t$ is the token vector $e_t$. The source writes `x` for it.
> - $\mathcal{F}_{\mathrm{seq}}$, $\mathcal{F}_{\mathrm{h}}$ — the two 1D DFTs of the layer: the first along the sequence dimension, the second along the hidden dimension. The source writes `F_seq` and `F_h`.
> - $\mathrm{FNet}$ — the Fourier mixing of the embedding: the map this note defines, as applied inside a layer of the FNet encoder.
> - $N$ — the length of the vector the DFT of Eq. (1) transforms: $T$ along the sequence dimension and $m$ along the hidden one.
> - $v$ — the length-$N$ vector the DFT of Eq. (1) transforms; $v_n$ its entry at position $n$.

```quote
Essentially, we replace the self-attention sublayer of each Transformer encoder layer with a Fourier sublayer, which applies a 2D DFT to its (sequence length, hidden dimension) embedding input – one 1D DFT along the sequence dimension, $\mathcal{F}_{\textrm{seq}}$, and one 1D DFT along the hidden dimension, $\mathcal{F}_{\textrm{h}}$: [...] $y=\Re\left(\mathcal{F}_{\textrm{seq}}\left(\mathcal{F}_{\textrm{h}}(x)\right)\right).$ (3) As indicated by Equation (3), we only keep the real part of the result; hence, we do not need to modify the (nonlinear) feed-forward sublayers or output layers to handle complex numbers.
```

## Remarks

- **What the source writes.** The source writes the sequence length and the hidden dimension `N` and `d_h`, the input matrix `x`, the output `y`, the two transforms `$\mathcal{F}_{\textrm{seq}}$` and `$\mathcal{F}_{\textrm{h}}$` and the DFT matrix `W`; this note writes the sequence length `T`, the width `m` and the input `e`, as the wiki writes them elsewhere, and names the map $\mathrm{FNet}$. Its DFT of Eq. (1) raises the constant $\mathrm{e}$ to the power $-{\frac{2\pi i}{N}}nk$ and sums over the positions $n$ of the input, and its DFT matrix of Eq. (2) has the entry $\mathrm{e}^{-{\frac{2\pi i}{N}}jk}/{\sqrt{N}}$ in row $j$ and column $k$; this note writes the exponential $\exp$ for the constant raised to a power, as the wiki's spelling rules ask, and quotes the source's own symbols as code above.
- **How the transform is computed.** On GPUs the source computes the DFT with the FFT, which costs $O(N \log N)$; as a matrix multiplication by `W` it would cost $O(N^2)$, which it reports is faster on TPUs for relatively shorter sequences, up to 4096 tokens, than the FFT (Section 3.3 and Appendix A.3). The entry records `log-linear`, the cost of the FFT, the implementation the source uses at the lengths it reports.
- **The layer inside the block.** The source's FNet encoder block is a Fourier sublayer followed by a feed-forward sublayer, with a residual connection and a layer normalization after each (Section 3.2, Figure 1 and Appendix A.3); this note defines the mixing layer, not the block around it.
- **No parameters, and alternatives.** Attempts to add learnable parameters around the DFT were "either detrimental or inconsequential" (Appendix A.3). The source also tried the Hadamard, Hartley and discrete cosine transforms: the Hartley transform matched the Fourier transform on GLUE, and the Hadamard and the discrete cosine transform lost about 2% and 4% of accuracy (Appendix A.3).
- **Left empty.** `state` and `key-value-sharing` are left out: the layer keeps nothing of the past when it generates — the source builds no FNet decoder and leaves decoders and encoder-decoder setups to future work (Section 5) — and the layer has no keys and no values, so the source states nothing that `key-value-sharing` records.
