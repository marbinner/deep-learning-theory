---
type: definition
kind: object
family: connection
summary: "A transformer whose inter-block residual connection is replaced by a learned weighted average of the embedded input and all earlier blocks."
axis: architecture
source: "[[pagliardini2024denseformer]]"
locator: "Section 3, DenseFormer; Section 3.1"
variant-of: "[[Residual connection]]"
topology: dense
streams: 1
mixing: learned
constraint: "None: the weights are trained freely."
review: draft
---

A **DenseFormer** is a transformer that changes the [[Residual connection|residual connection]] between blocks: the input of block $l$ is a learned weighted average of the embedded input and the outputs of all earlier blocks, with one learned weight for each source, in place of the fixed skip connection from the block before. With $L$ blocks $g_1, \dots, g_L$, each a self-attention layer followed by a feed-forward network, and $h^{(0)}$ the embedded token sequence,

$$h^{(l)} = g_l\bigl(u^{(l-1)}\bigr), \qquad u^{(l)} = \sum_{j=0}^{l} \alpha_{l,j} \, h^{(j)}, \qquad u^{(0)} = h^{(0)},$$

for $l = 1, \dots, L$, and the output of the network is $u^{(L)}$. The weights $\alpha_{l,0}, \dots, \alpha_{l,l}$ are the only additional parameters, $\sum_{l=1}^{L}(l+1) = L(L+3)/2$ of them, and they are initialized with $\alpha_{l,l} = 1$ and the others zero, so that the network starts as a standard transformer.

```quote
The only change to the original architecture is the addition of a Depth Weighted Average module (DWA) after each transformer block. A DWA module at depth $i$ performs a weighted average between (i) the output from the current block $B_{i}$, (ii) the output of all previous blocks $B_{j<i}$, and (iii) the embedded input $X_{0}$. The weights of the weighted-average for the $\text{DWA}_{i}$ module at depth $i$ are $\alpha_{i,0},\ldots,\alpha_{i,i}$. A visual summary can be seen in Fig 1(a). The elements of the $\alpha$ matrix are the only additional parameters of our method. More formally, our DenseFormer model can be summarized as follows:

$\displaystyle X_{0}$
$\displaystyle:=\text{Embedding}(X)$

$\displaystyle Y_{0}$
$\displaystyle:=X_{0}$

$\displaystyle\forall i=1,\dots d,\ X_{i}$
$\displaystyle:=B_{i}(Y_{i-1})$

$\displaystyle\forall i=1,\dots d,\ Y_{i}$
$\displaystyle:=\text{DWA}_{i}(\{X_{0},\ldots,X_{i}\})$

$\displaystyle=\sum_{j=0}^{i}\alpha_{i,j}\cdot X_{j}$

$\displaystyle\text{DenseFormer}(X)$
$\displaystyle:=Y_{d}.$
```

> [!notation]
> - $h^{(l)}$ — the representation that block $l$ produces; $h^{(0)}$ is the embedded token sequence.
> - $u^{(l)}$ — the input to block $l+1$: the depth-weighted average of $h^{(0)}, \dots, h^{(l)}$; $u^{(0)} = h^{(0)}$.
> - $g_l$ — block $l$: a self-attention layer followed by a feed-forward network.
> - $\alpha_{l,j}$ — the learned weight of the representation $h^{(j)}$ in the average that forms $u^{(l)}$.
> - $s$ — the DWA period: a DWA module is placed after every $s$ blocks.

## Remarks

- The source writes the depth as `d`, the representations as `X_i` and `Y_i`, the block as `B_i` and the weights as `\alpha_{i,j}`; here they are $L$, $h^{(l)}$ and $u^{(l)}$, $g_l$, and $\alpha_{l,j}$, because $d$ is the input dimension in this wiki.
- The source's **dilation** factor $k$ sets to zero the weights of every source whose block index is not congruent to the index of the DWA module modulo $k$, and its **DWA period** $s$ places a DWA module only after every $s$ blocks; the source writes the period as `p` and calls the resulting model a `kxp`-DenseFormer, of which the full form is the `1x1` case. The two reduce the computational overhead of the DWA modules to $1/(ks)$ of the full form (Sections 3.2-3.3), and the paper reports that $4 \times 5$ seems to offer the best compromise between speed and perplexity (Section 4.1).
- Unlike [[Dense connectivity]], which concatenates the outputs of all earlier layers, a DenseFormer sums them with learned weights, so the width of the representation does not grow with depth.
- With $\alpha_{l,l} = 1$ and the other weights zero the module is the identity, so the model reduces to the standard transformer; the source starts training from this initialization and reports that the learned weights keep a structured pattern, with large weights on the current and adjacent blocks and on the input embedding (Section 5).
