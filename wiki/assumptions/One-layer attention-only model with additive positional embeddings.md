---
type: assumption
summary: "The model is a one-layer attention-only transformer with additive token and positional embeddings shared across heads, a dedicated query token, a linear threshold readout at its residual, and exact computation with unrestricted dimensions."
axis: architecture
source: "[[viswanathan2026formally]]"
locator: "Section 2, the Setup and Equation 2"
review: draft
---

The model is a one-layer, attention-only transformer based on multi-head attention, with a dedicated query token at the last position of the sequence and a linear threshold readout at that position. The input is $N$ bits, presented as $N$ tokens followed by the query token; every position is represented by the sum of a token embedding and a positional embedding, and the embedded sequence is shared by all $J$ heads. At the query position the head outputs are added to the residual of the query token, and $f$ is computed exactly when the inputs labelled $0$ and $1$ are linearly separable at the readout position; the model and head dimensions are unrestricted. The head count $J$ this wiki writes for the source's `H`.

```quote
We study a one-layer, attention-only transformer based on multi-head attention (Vaswani et al., 2017), followed by a linear threshold readout at the position of a dedicated query token $q$ [...] Each position is represented by the sum of a token embedding and a positional embedding, and the resulting embedded sequence is shared by all $H$ heads. [...] At this position, the head outputs are added to the residual $\mathbf{u}_{q}$, yielding $\mathbf{h}_{q}(\mathbf{x})$. Thus, $f$ is represented exactly when the inputs labelled $0$ and $1$ are linearly separable at the readout position $\mathbf{h}_{q}(\mathbf{x})$ [...]

$$\bigl[f(\mathbf{x})=1\quad\Longleftrightarrow\quad\left\langle\mathbf{w},\mathbf{h}_{q}(\mathbf{x})\right\rangle>\tau\bigr].$$
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.

## Remarks

- The condition restricts the architecture alone: it says nothing about the data, the target, the initialization, the objective, the algorithm or the regime. The target function is the Boolean function the model computes exactly, on every input of the cube.
- The model differs from the joint-embedding, attention-only model of [[One-layer attention-only Boolean computation]]: here the embedding of every position is a token part plus a position part, shared across heads, and the readout is a linear threshold at the query position rather than the source's two-logit arg-max. Every model of this kind is one of the models of [[One-layer attention-only Boolean computation]] in its additive regime, with the readout chosen by the source's Theorem 8 to be equivalent.
- The source's Appendix C compares this model with the concurrent models of [[hsuxu2026attention]] and [[rajaraman2026head]]: the former omits positional embeddings, the latter counts heads in the same exact-computation setting.