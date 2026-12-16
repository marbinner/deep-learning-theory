---
type: definition
kind: object
summary: "A sequence of key-value pairs in which every query is a key seen earlier, and the answer is the value paired with it, at every position at once."
axis: target
source: "[[arora2023zoology]]"
locator: "Definition 3.1"
about: ["[[Memory for selective recall]]"]
review: draft
---

A **multi-query associative recall task** fixes a vocabulary of tokens and a stream of key-value pairs written into it, and asks, at every position of the stream, for the value paired with the key that the token at that position repeats. The input is a sequence of tokens $x_0, \dots, x_{T-1}$ drawn from a vocabulary of size $c$; a position $i$ is a query whose key is the token $x_i$, and the answer there is the token $x_{j+1}$ for the earlier position $j < i$ with $x_j = x_i$; the source says nothing of the answer at a position whose token appears nowhere earlier. The pairs are written into the stream one after another, so the query at position $i$ is answered by a token at a position before it, and every query position is answered in the same pass.

> [!notation]
> - $c$ — the size of the vocabulary of tokens that a stream of key-value pairs is drawn from.
> - $T$ — the length of the stream: the number of token positions of one input.

```quote
We are given an input sequence
$\bm{x}=\{x_{0},\ldots,x_{N-1}\}$ where each $x_{i}\in C$ is a token drawn from a vocabulary of size $c=|C|$.
The task
is to check, for every query
$1\leq i<N$, whether there exists a
$0\leq j<i$ such that $\bm{u}_{i}\equiv\bm{u}_{j}$. If so, output $\bm{u}_{j+1}$.
```

## Remarks

- The source names the task multi-query associative recall and writes it `Mqar`; its definition is quoted above with its own symbols, `N` for the length of the sequence, `C` for the vocabulary and `u` for its tokens. This note writes the length $T$, which the wiki gives to the length of a sequence, and the tokens $x_i$.
- The synthetic procedure of the source (Appendix E, Procedure 1) writes a number of pairs at the start of the sequence and repeats each key later at a distance drawn from a power law, so that the number of distinct distances between a query and its key grows with the length of the sequence. The theoretical section states its bounds for the definition above and for a version that takes tuples of three tokens, which is more general and ports back with a constant blow-up in the number of parameters (Appendix H.7.1).
- The variants of the task in the literature differ in what varies from example to example. [[huang2025input]] draws the keys from a set of its own size and the values and the noise from a vocabulary of its own, writes those pairs first and then shuffles the keys among noise tokens, and scores the query positions alone; [[arora2023zoology]] scores every position and gives no separate noise tokens. Both are instances of the definition above, with the noise tokens drawn from the same vocabulary.
- The task is the probe of sequence models that the associative-recall gap is measured on: [[arora2023zoology]] find that tokens which repeat a bigram of the context, which they call AR hits, account for 82% of the perplexity gap between gated-convolution models and attention on the Pile (Section 3.1). It is not the [[Key-value retrieval task]] of [[liu2024lost]], which asks for one key of a JSON object and not for every key at once, nor the [[Copy task]] of [[jelassi2024repeat]], which asks for a string after a copy token.