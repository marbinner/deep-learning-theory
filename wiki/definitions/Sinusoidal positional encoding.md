---
type: definition
kind: object
family: positional-encoding
axis: architecture
summary: The sinusoidal positional encoding adds to each token embedding sines and cosines of position at a geometric progression of wavelengths; a fixed offset is a linear map of it, the paper's reason to expect relative positions to be learned.
source: "[[vaswani2017attention]]"
locator: "Section 3.5"
review: draft
---

A **sinusoidal positional encoding** is a vector $\mathrm{PE}_{\mathrm{pos}} \in \mathbb{R}^{d_{\text{model}}}$ added to the embedding of the token at position $\mathrm{pos}$ of a sequence,

$$\mathrm{PE}_{(\mathrm{pos},\, 2r)} = \sin\!\left(\mathrm{pos}/10000^{2r/d_{\text{model}}}\right), \qquad \mathrm{PE}_{(\mathrm{pos},\, 2r+1)} = \cos\!\left(\mathrm{pos}/10000^{2r/d_{\text{model}}}\right),$$

where $r$ is the index of the pair of coordinates. Each dimension of the encoding is a sinusoid, and the wavelengths form a geometric progression from $2\pi$ to $10000 \cdot 2\pi$. The model has no recurrence and no convolution, so this is how order information enters: it is added to the input embeddings at the bottom of the encoder and the decoder stacks, and has the same dimension as the embeddings. The paper chose it because it hypothesised that the function would let the model easily learn to attend by relative positions, since for any fixed offset $k$ $\mathrm{PE}_{\mathrm{pos}+k}$ can be represented as a linear function of $\mathrm{PE}_{\mathrm{pos}}$, and because it may allow extrapolation to sequence lengths longer than those seen in training; learned positional embeddings gave nearly the same result (Table 3, row (E)).

> [!notation]
> - $\mathrm{pos}$ — the position of a token in the sequence, from $0$ onwards.
> - $\mathrm{PE}_{\mathrm{pos}}$ — the positional encoding of position $\mathrm{pos}$, in $\mathbb{R}^{d_{\text{model}}}$.
> - $r$ — the index of a pair of coordinates of the encoding: coordinate $2r$ is a sine and $2r+1$ a cosine.
> - $\mathrm{PE}$ — the positional encoding; with a subscript it is the encoding of that position.

```quote
Since our model contains no recurrence and no convolution, in order for the model to make use of the order of the sequence, we must inject some information about the relative or absolute position of the tokens in the sequence. To this end, we add "positional encodings" to the input embeddings at the bottoms of the encoder and decoder stacks. [...] In this work, we use sine and cosine functions of different frequencies: $$PE_{(pos,2i)}=sin(pos/10000^{2i/d_{\text{model}}}) \qquad PE_{(pos,2i+1)}=cos(pos/10000^{2i/d_{\text{model}}})$$ where $pos$ is the position and $i$ is the dimension. That is, each dimension of the positional encoding corresponds to a sinusoid. The wavelengths form a geometric progression from $2\pi$ to $10000\cdot 2\pi$. We chose this function because we hypothesized it would allow the model to easily learn to attend by relative positions, since for any fixed offset $k$, $PE_{pos+k}$ can be represented as a linear function of $PE_{pos}$.
```

## Remarks

- The claim that a fixed offset is a linear map of the encoding is the paper's stated reason for the choice, not a result it proves; the paper says the sinusoidal version was chosen because it *may* allow extrapolation to longer sequences, and the variation study finds learned embeddings nearly as good.
- The encoding is added to the embeddings and the sum is then passed through the stack; it is not a learned object in the original model, although [[Learned absolute position embeddings|learned embeddings]] are an alternative the paper tried.
- What positional information does to what a transformer can express, and how far a trained model extrapolates in length, are the subjects of the planned page on the [[Positional encoding|positional encoding]].