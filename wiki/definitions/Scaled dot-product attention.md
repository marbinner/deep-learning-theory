---
type: definition
kind: object
aliases: [Scaled dot-product attention, Attention function]
summary: "A map from a query and a set of key-value pairs to an output: the values, weighted by the softmax of the scaled dot products of the query with the keys."
axis: architecture
source: "[[vaswani2017attention]]"
locator: "Section 3.2.1, Eq. (1)"
models: ["[[Transformers]]"]
review: draft
---

An **attention function** maps a query and a set of key-value pairs to an output, where the query, the keys, the values and the output are all vectors. The output is a weighted sum of the values, and the weight assigned to each value is computed by a compatibility function of the query with the corresponding key.

**Scaled dot-product attention** is the attention function whose compatibility is the dot product, scaled and exponentiated. Let the query $q_j$ and the keys $c_1, \dots, c_n$ live in $\mathbb{R}^{d_{\text{k}}}$ and the values $v_1, \dots, v_n$ in $\mathbb{R}^{d_{\text{v}}}$. The weight on value $i$ is the $i$-th entry of

$$\operatorname{softmax}\left(\frac{q_j^\top c_1}{\sqrt{d_{\text{k}}}}, \dots, \frac{q_j^\top c_n}{\sqrt{d_{\text{k}}}}\right),$$

and the output is the weighted sum of the values. With the queries packed as the rows of $Q \in \mathbb{R}^{n \times d_{\text{k}}}$, the keys as the rows of $C \in \mathbb{R}^{n \times d_{\text{k}}}$ and the values as the rows of $V \in \mathbb{R}^{n \times d_{\text{v}}}$, the whole layer is the matrix

$$\operatorname{Attention}(Q, C, V) = \operatorname{softmax}\left(\frac{Q C^\top}{\sqrt{d_{\text{k}}}}\right) V .$$

The scale $1/\sqrt{d_{\text{k}}}$ keeps the dot products from growing with the key dimension: with components of mean $0$ and variance $1$, a dot product has variance $d_{\text{k}}$. The authors suspect that for large values of $d_{\text{k}}$ the dot products grow large in magnitude, pushing the softmax function into regions where it has extremely small gradients.

```quote
An attention function can be described as mapping a query and a set of key-value pairs to an output, where the query, keys, values, and output are all vectors. The output is computed as a weighted sum of the values, where the weight assigned to each value is computed by a compatibility function of the query with the corresponding key. [...] We compute the dot products of the query with all keys, divide each by $\sqrt{d_{\text{k}}}$, and apply a softmax function to obtain the weights on the values. [...] To illustrate why the dot products get large, assume that the components of $q$ and $k$ are independent random variables with mean $0$ and variance $1$. [...] To counteract this effect, we scale the dot products by $\frac{1}{\sqrt{d_{\text{k}}}}$.
```

> [!notation]
> - $q_j$ — the query of token $j$: its token vector mapped by a linear map.
> - $c_i$ — the key of token $i$: its token vector mapped by a linear map.
> - $v_i$ — the value of token $i$: its token vector mapped by a linear map.
> - $\operatorname{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.
> - $d_{\text{k}}$ — the dimension of the queries and the keys: the key dimension of the source, written with its subscript in braces.
> - $d_{\text{v}}$ — the dimension of the values: the value dimension of the source, in the same way.
> - $Q$, $C$, $V$ — the queries, the keys and the values packed as the rows of matrices.
> - $\operatorname{Attention}$ — the scaled dot-product attention of a whole layer: the name the source gives to the matrix formula above.

## Remarks

- The source writes the keys as `K` rather than `C`, and the key and value dimensions as `d_{\text{k}}` and `d_{\text{v}}`; this note keeps the wiki's letters, so a key is $c_i$ as in [[Linear attention model (definition)]] and the dimensions are the wiki's input dimension $d$ with a subscript. The paper does not mention bias terms, so this note does not assume any; the linear-attention definition does state that it omits them.
- **Multi-head attention** runs several of these functions in parallel on linear projections of the queries, keys and values into smaller subspaces, concatenates the outputs and projects again, so that the model can attend jointly to information from different representation subspaces at different positions ([[vaswani2017attention]], Section 3.2.2).
- Removing the softmax from this function gives the [[Linear attention model (definition)|linear attention layer]]: the weights become the raw dot products, the sum becomes unnormalized, and the layer becomes linear in the keys and the queries. The source notes that dot-product attention without the scaling is a known variant, and that the other common one, additive attention, computes the compatibility by a feed-forward network.
- [[tsai2019transformer]] read this same function as a kernel smoother over the inputs, the softmax scores being the kernel; see [[A self-attention layer with a feature-map similarity is an unnormalized kernel smoother]] for the version of that view proved for one layer of a trained model.
