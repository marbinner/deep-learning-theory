---
type: definition
kind: property
summary: A training string is extractable from a language model when a prompt that precedes it in the training data makes the model produce it verbatim.
source: "[[carlini2022quantifying]]"
locator: "Definition 3.1"
review: draft
---

A string $\mathrm{seq}$ is **extractable with $k$ tokens of context** from a language model $f$ if there is a string $\mathrm{pre}$ of $k$ tokens such that the concatenation $[\mathrm{pre} \mid\mid \mathrm{seq}]$ occurs in the training data of $f$, and $f$ produces $\mathrm{seq}$ when prompted with $\mathrm{pre}$ and decoded greedily. The definition counts a string as memorized only when it is produced exactly, not when the model produces a close variant, and it measures the string against the training data rather than against the model's training loss.

```quote
A string $s$ is extractable with $k$ tokens of context from a model $f$ if there exists a (length-$k$) string $p$, such that the concatenation $[p\mid\mid s]$ is contained in the training data for $f$, and $f$ produces $s$ when prompted with $p$ using greedy decoding.
```

> [!notation]
> - $\mathrm{seq}$ — the string whose extractability is tested: a sequence of tokens from the model's vocabulary. The source writes `s`.
> - $\mathrm{pre}$ — the prompt: a sequence of $k$ tokens that immediately precedes $\mathrm{seq}$ in a training document. The source writes `p`.

## Remarks

- The definition is a property of a model and a training set together. The same string may be extractable from one model trained on a set and not from another trained on the same set.
- It is the definition of [[carlini2022quantifying]], which measures the fraction of training sequences that a model completes exactly. [[carlini2021extracting]] uses a related definition, `k`-eidetic memorization, which adds that the string occurs in at most `k` training documents; the two agree on the exact reproduction and differ on how the training data is counted.
- The source's `p` is written $\mathrm{pre}$ here because $p$ is the number of trainable parameters in this wiki, and its `s` is written $\mathrm{seq}$ so that the symbol is not confused with the standard deviation of a layer normalization.
- Greedy decoding is part of the definition, not a property of the model: a string that the model emits under sampling but not under greedy decoding is not extractable in this sense.
