---
type: definition
kind: quantity
summary: The mutual information between a representation and a linguistic property, the quantity that information-theoretic probing estimates from below, with a probe's accuracy.
source: "[[pimentel2020information]]"
locator: "Section 2.2, Eq. (5)"
review: draft
---

Let $Z$ be the [[Probing classifier|representation]] of a token and $T$ the [[Probing classifier|property]] to be read from it, as random variables over a corpus. The **mutual information** between the representation and the property is

$$\mathrm{I}(T;Z)=\mathrm{H}(T)-\mathrm{H}(T\mid Z),$$

where $\mathrm{H}(T)$ is the entropy of the property and $\mathrm{H}(T\mid Z)$ the conditional entropy of the property given the representation,

$$\mathrm{H}(T\mid Z)=\sum_{\mathbf{s}}\sum_{i}p(\mathbf{s},i)\,\mathrm{H}\bigl(T\mid Z=\mathbf{r}_{\mathbf{s},i}\bigr).$$

A probe $q_\theta(t\mid r)$ that predicts the property from the representation gives a lower bound on it:

$$\mathrm{I}(T;Z)\;\geq\;\mathrm{H}(T)-\mathrm{H}_{q_\theta}(T\mid Z),$$

where $\mathrm{H}_{q_\theta}(T\mid Z)$ is the cross-entropy of the property under the probe; the bound is tighter the closer the probe is to the conditional distribution of the property given the representation, in the sense of the Kullback–Leibler divergence.

```quote
The task of supervised probing is an attempt to ascertain how much information a specific representation $\mathbf{r}$ tells us about the value of $t$. This is naturally operationalized as the mutual information, a quantity from information theory: [...] Since the KL divergence is always positive, we may lower-bound the desired mutual information [...] This bound gets tighter, the more similar—in the sense of the KL divergence—$q_{{\boldsymbol{\theta}}}(\cdot\mid\mathbf{r})$ is to the true distribution $p(\cdot\mid\mathbf{r})$.
```

> [!notation]
> - $T$ — the random variable of the linguistic property: the analysis, such as a part-of-speech tag, that the probe is trained to predict.
> - $Z$ — the representation-valued random variable: the output of the contextualized embedder for a token in its sentence. The source writes it `R`.
> - $r$ — a value of the representation $Z$: one vector in the representation space.
> - $\mathbf{s}$ — a sentence: a sequence of tokens of the vocabulary, from which the sentences of the corpus are drawn.
> - $\mathbf{r}_{\mathbf{s},i}$ — the representation of the token at position $i$ of the sentence $\mathbf{s}$.
> - $q_\theta$ — a probe: the conditional distribution the probe gives to the property given the representation.
> - $\mathrm{I}(T;Z)$ — the mutual information between the property $T$ and the representation $Z$.
> - $\mathrm{H}$ — the entropy of a random variable or of its distribution.

## Remarks

The source writes the representation as `R` and the sums of the conditional entropy over sentences and positions, and takes the representation to be the output of the contextualized embedder, so that the pair $(T, Z)$ carries no more randomness than the sentence itself. This note writes the representation as $Z$, because $R$ is the risk throughout the wiki; the notation block follows the [[Unique contextual embeddings]] note, which declares the same symbols.

The bound is a lower bound on the mutual information, and it is what a probe's empirical cross-entropy measures: the better the probe predicts the property from the representation, the tighter the bound, and the larger the quantity that probing estimates. The paper's reading is that one should therefore always take the probe that performs best on the task, whatever its complexity, since the best-performing probe gives the tightest bound on the mutual information.

This is the quantity that [[A contextual representation carries as much information as its sentence]] is about, and the one whose estimate the experiments of [[pimentel2020information]] report as the gain over type-level baselines.