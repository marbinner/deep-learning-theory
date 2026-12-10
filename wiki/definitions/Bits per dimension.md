---
type: definition
kind: quantity
summary: The average negative logarithm, in base two, of the probability the model gives to the next token, over the tokens of a document.
source: "[[lotfi2024languagemodels]]"
locator: "Section 4.3"
about: ["[[Non-vacuous generalization bounds at scale]]"]
review: draft
---

For an autoregressive model that gives the conditional probability $p(x_i \mid x_{<i})$ to the token $x_i$ given the tokens before it, the **bits per dimension** of a document $X$ of $\mathrm{T}$ tokens is

$$\mathrm{BPD}(X) = -\frac{1}{\mathrm{T}}\sum_{i=1}^{\mathrm{T}} \log_2 p(x_i \mid x_{<i}) ,$$

the average number of bits needed to code the tokens of the document under the model. A uniform model over a vocabulary of size $V$ has bits per dimension $\log_2 V$, which is the random-guess value against which the bounds of [[lotfi2024languagemodels]] are non-vacuous.

```quote
The BPD decomposes as the average over the negative log probabilities, $\displaystyle\mathrm{BPD}(h,X) =-\frac{1}{k}\sum_{i}^{k}\log_{2}p_{h}(x_{i}|x_{<i}).$ [...] Random guess performance is $\log_{2}V$ for BPD and $1-k/V$ for Top-k Error.
```

> [!notation]
> - $\mathrm{BPD}$ — the bits per dimension of a document under a language model.
> - $V$ — the size of the vocabulary of the language model: the number of tokens the model's probabilities range over.
> - $\mathrm{T}$ — the length of the document in tokens.

## Remarks

- The source writes the bits per dimension of the model on the document $X$ as code BPD(h,X), for the hypothesis of the source, written code h there; here the model is understood from the context, and the document is the argument.
- The bound of [[The test loss of a language model is bounded by its empirical loss and its compressed size]] is computed on this loss after prediction smoothing, which mixes the model's token probabilities with a uniform distribution over the vocabulary and puts the loss in a bounded interval; the smoothed quantity is what the theorem bounds.
- The bits per dimension is a per-token quantity averaged over the document; the samples of the bound are whole documents, drawn independently.