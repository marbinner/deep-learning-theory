---
type: definition
kind: object
family: positional-encoding
summary: "Position interpolation extends the context window of a rotary model by scaling each position index down into the range the model was pretrained on, before the rotary embedding is applied."
axis: architecture
source: "[[chen2023extending]]"
locator: "Section 2.3, Eq. (4)"
scheme: rotary
learned: no
applied-to: queries-and-keys
variant-of: "[[RoPE]]"
about: ["[[Positional encoding]]"]
review: draft
---

Let a model with the [[RoPE|rotary position embedding]] be pretrained on sequences of length at most $n_{\text{train}}$ tokens, and let the position of an input token in the extended window be $\mathrm{pos} \in [0, n_{\text{new}})$, with $n_{\text{new}} > n_{\text{train}}$. **Position interpolation** applies the rotary embedding not at $\mathrm{pos}$ but at the scaled position $\mathrm{pos}\, n_{\text{train}} / n_{\text{new}}$:

$$\mathrm{RoPE}\left(\mathbf{w}, \mathrm{pos}\, \frac{n_{\text{train}}}{n_{\text{new}}}\right),$$

where $\mathbf{w}$ is the query or the key vector the encoding is applied to. Every position of the longer window is mapped into the range $[0, n_{\text{train}})$ the model saw in pre-training, and the largest relative distance between two positions, as an input to the embedding, falls from $n_{\text{new}}$ to $n_{\text{train}}$. The scaling introduces no trainable parameter and changes the architecture in no way; in the Position Interpolation setup the source fine-tunes the extended model with the next-token prediction objective for 1000 steps unless otherwise specified, while the direct fine-tuning method it compares against uses 10000 steps (Section 3.1) and the separate summarization fine-tuning runs for 10 epochs (Section 3.5). The source defines the transformation for the rotary encoding LLaMA uses and demonstrates it on pretrained LLaMA models.

> [!notation]
> - $n_{\text{train}}$ — the context window the model was pretrained at, in tokens; the source writes `L`.
> - $n_{\text{new}}$ — the extended context window, in tokens; the source writes `L'`.

```quote
Therefore, instead of extrapolate the attention score in Eqn. 3 to $s>L$, how about we define an attention score $\tilde{a}(s)=a(Ls/L^{\prime})$ where $L^{\prime}$ is the longer context window? [...] we replace RoPE $\mathbf{f}$ by $\mathbf{f}’$ [...] We call this transformation on the position encoding Position Interpolation. In this step, we reduce position indices from $[0,L^{\prime})$ to $[0,L)$ to match the original range of indices before computing RoPE. [...] Since we align the ranges of position indices and relative distances before and after extension, we mitigate the effect on attention score computation due to context window extensions, which can allow the model easier to adapt.
```

## Remarks

- The method changes where the encoding is evaluated, not the encoding: the angles $\omega_j = c^{-2j/d_{\text{head}}}$ keep the base $c = 10000$ the model was pretrained with (Section 2.1), and the rescaling `m L / L'` of the source's Eq. (4) is applied at inference and during fine-tuning alike.
- The source writes the rescaled score as `\tilde{a}(s) = a(Ls/L')`, the tilde for the interpolated score and `a` for the original one: the interpolated attention score is the original score evaluated at the scaled relative distance, which is why the maximum relative distance enters the embedding at $n_{\text{train}}$ rather than $n_{\text{new}}$ (Section 2.3).
- The rescaling adds no weight and modifies no architecture (Section 2.3), so the infrastructure and the optimisation of the original model can be reused; in the main setup the source primarily fine-tunes the extended LLaMA models with next-token prediction on the Pile for 1000 steps, while also comparing RedPajama and using a separate 10-epoch summarization fine-tuning, to extend 2048-token windows to 8192 or 32768 tokens (Sections 2.3, 3.1 and 3.5).
- The interpolation bound of Theorem 2.1, which bounds the difference between the interpolated attention score and the linear interpolation of its two grid points, is a separate result of the same paper, summarised in [[chen2023extending]]; it is not part of this definition. The trigonometric expansion of the score that the paper writes to explain why extrapolation fails is likewise a result of the paper, not of this entry.
- The fine-tuning the source pairs with the rescaling is a procedure of its own: the definition here is the rescaling alone. The source does not discuss whether the extended model still satisfies [[Pretrained on a context window of a fixed length]] after fine-tuning at the longer length.