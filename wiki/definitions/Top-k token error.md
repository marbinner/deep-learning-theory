---
type: definition
kind: quantity
summary: The proportion of the tokens of a document that the model's most probable guess does not get right, averaged over the positions of the document.
source: "[[lotfi2024languagemodels]]"
locator: "Section 6.2"
about: ["[[Non-vacuous generalization bounds at scale]]"]
review: draft
---

For an autoregressive model that gives the conditional probability $p(x_i \mid x_{<i})$ to the token $x_i$ at position $i$ of a document, given the tokens before it, the **top-$k$ token error** of a document of $\mathrm{T}$ tokens is the proportion of its positions at which the true token is not among the $k$ tokens of largest probability:

$$\mathrm{err}_k(X) = \frac{1}{\mathrm{T}}\sum_{i=1}^{\mathrm{T}} \mathbf{1}\bigl\{ x_i \notin \operatorname{top-}k\text{ of } p(\cdot \mid x_{<i}) \bigr\} .$$

For $k = 1$ it is the proportion of tokens that the model's most probable guess does not get right. A uniform model over a vocabulary of size $V$ has top-$k$ token error $1 - k/V$, which is the random-guess value against which the bounds of [[lotfi2024languagemodels]] are non-vacuous. The source's risk (code `$R$`) is the proportion of tokens accurately predicted within a document — the accuracy — and the wiki's $\mathrm{err}_k$ is its complement; the quote below supports the random-guess values $1 - k/V$ and the Top-1 formula, not the direction of the wiki's formula. The general top-$k$ definition above is the wiki's generalization of the source's Top-1 formula, consistent with those random-guess values.

> [!notation]
> - $\mathrm{err}_k$ — the top-$k$ token error of a document.
> - $V$ — the size of the vocabulary of the language model: the number of tokens the model's probabilities range over.
> - $\mathrm{T}$ — the length of the document in tokens.

```quote
For instance, the Top-1 Error Bound refers to the upper bound on the expected Top-1 error per token averaged over the document $R(h,X_{k})=\frac{1}{L}\sum_{i=1}^{L}\mathbf{1}{[\operatorname{argmax_{x_{i}}}p(x_{i}|x_{<i}=x_{<i}^{k})=x_{i}^{k}]}$, where the upper index $k$ denotes the document index and the lower index $i$ denotes the position within the document. [...] Random guess performance is $\log_{2}V$ for BPD and $1-k/V$ for Top-k Error.
```

## Remarks

- The source reports bounds on this quantity for $k = 1$, $10$ and $100$ for GPT-2 models pretrained on OpenWebText, and uses "vacuous" of a bound that does not beat the random-guess value $1 - k/V$.
- The samples of the bound are whole documents; the error is averaged within a document, so the bound is on the expected document-level average.