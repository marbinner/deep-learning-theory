---
type: assumption
summary: Every contextualized embedding is unique, so that a contextualized representation can be mapped back to its sentence and its word type.
axis: data
source: "[[pimentel2020information]]"
locator: "Assumption 1"
review: draft
---

Every [[Probing classifier|probing]] result of [[pimentel2020information]] that reads a representation as carrying the information of a whole sentence rests on this condition. Let the embedder $E$ map a sentence $\mathbf{s}$ and a position $i$ to a vector, and let the representation of the token at that position be that vector. The assumption is that distinct sentences and positions give distinct vectors:

$$(\mathbf{s}\neq\mathbf{s}^{\prime}) \;\text{or}\; (i\neq j) \;\Rightarrow\; E(\mathbf{s})_{i}\neq E(\mathbf{s}^{\prime})_{j}.$$

The paper calls it mild: a contextualized embedder maps a countable set of sentences into $\mathbb{R}^d$, an uncountable space, so two embeddings colliding is an event of probability zero under any continuous draw of the vectors.

```quote
Every contextualized embedding is unique, i.e., for any pair of sentences $\mathbf{s},\mathbf{s}^{\prime}\in\mathcal{V}^{*}$, we have $(\mathbf{s}\neq\mathbf{s}^{\prime})\mid\mid(i\neq j)\Rightarrow\textsc{bert}(\mathbf{s})_{i}\neq\textsc{bert}(\mathbf{s}^{\prime})_{j}$ for all $i\in\{1,\ldots|\mathbf{s}|\}$ and $j\in\{1,\ldots,|\mathbf{s}^{\prime}|\}$.
```

> [!notation]
> - $E$ — the contextualized embedder: the map from a sentence and a position to the representation of the token at that position in its sentence.
> - $\mathbf{s}$ — a sentence: a sequence of tokens of the vocabulary, from which the sentences of the corpus are drawn.
> - $T$ — the random variable of the linguistic property: the analysis, such as a part-of-speech tag, that the probe is trained to predict.

## Remarks

The source states the assumption for the multilingual BERT and writes it with `\mid\mid` for "or"; this note writes "or" in words inside the formula. It writes the embedder as `bert` and the representation of the token at position $i$ of the sentence $\mathbf{s}$ as a bold vector; this note writes the embedder as $E$ and keeps the source's formula in the quote.

Under this assumption the embedder is a bijection between sentences and sequences of embeddings, which is what makes [[A contextual representation carries as much information as its sentence]] provable: the representation loses no information about the property, because it loses no information about the sentence.

The assumption is about the representation of a token in its context and not about the probe. A probe fitted after the representation is a separate object, and the results about probes do not need it.