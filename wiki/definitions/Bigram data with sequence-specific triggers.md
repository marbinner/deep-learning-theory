---
type: definition
kind: object
summary: A sequence model in which a few trigger tokens are followed by output tokens drawn for each sequence, while every other transition follows a global bigram distribution.
axis: [data, target]
source: "[[bietti2023birth]]"
locator: "Section 3"
review: draft
---

**Bigram data with sequence-specific triggers** is the synthetic sequence model of [[bietti2023birth]]. A sequence is generated from a global bigram language model except at a few **trigger tokens**: the transitions out of a trigger are replaced, in every sequence, by a distribution on an **output token** drawn for that sequence. A trigger is therefore always followed by its output, so that the output must be read from the context after the first occurrence of the trigger, while every other token can be predicted from the global bigram statistics.

The vocabulary is finite and a sequence has length $T$. A few triggers are drawn or fixed in advance, and each is followed by its own output token.

```quote
Our model for sequences consists of a generic bigram language model (i.e., Markov chain), but where the transitions for a few trigger tokens denoted $q_{k}$ are modified in each sequence to always be followed by some output tokens $o_{k}$. Let $K$ be the number of trigger tokens, and fix the following distributions over the vocabulary $[N]$: $\pi_{b}(\cdot|i)$, $\pi_{u}$, $\pi_{o}(\cdot|i)$ and $\pi_{q}$, for $i\in[N]$. [...] Sample $z^{n}_{1}\sim\pi_{u}$ and $z^{n}_{t}|z^{n}_{t-1}\sim p_{n}(\cdot|z^{n}_{t-1})$ for $t=2,\ldots,T$, where $$p_{n}(j|i)=\begin{cases}\pi_{b}(j|i),&\text{ if }i\notin\{q_{k}\}_{k}\\ \1\{j=o_{k}\},&\text{ if }i=q_{k}.\end{cases}$$
```

> [!notation]
> - $T$ — the length of the sequence: its number of tokens.
> - $q_k$ — a trigger token.
> - $a_k$ — the output token that follows the trigger $q_k$ in a sequence.

## Remarks

- The source writes the sequence as `z^n_{1:T}`, where `n` indexes the sequence; the wiki writes $T$ for the length and does not name the sequence index.
- The source also uses the distribution `pi_q` of random triggers and `pi_o` of outputs, the global unigram distribution `pi_u` and the global bigram conditionals `pi_b`; the definition states what they do in words, without giving them letters, because `pi` is the circle constant of the wiki.
- The paper calls the data a bigram language model; the wiki keeps the name because the model is first-order Markov, as in [[Markov chain sequence data (definition)]], and differs from it in the sequence-specific triggers.