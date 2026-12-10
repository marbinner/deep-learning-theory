---
type: definition
kind: object
summary: A sequence of Boolean circuits, one for each input length, that decides a language when the circuit of length N decides each input of that length.
source: "[[merrill2022saturated]]"
locator: "Section 4"
review: draft
---

A **circuit family** is a sequence $\{C_N\}_{N\in\mathbb{N}}$ of [[Boolean circuit|Boolean circuits]], where $C_N$ is the circuit for input length $N$. It recognizes a language $A\subseteq\{0,1\}^{\star}$ when $z\in A$ exactly if $C_{|z|}(z)=1$, for every bitstring $z$. The family is non-uniform: it may use a different circuit for each input length, and the circuits need not be produced by any one algorithm.

```quote
A circuit family is an ordered set of circuits $\{C_{n}\}_{n\in\mathbb{N}}$ where each circuit is identified with a particular input size $n$. We say a circuit family recognizes a formal language $\mathcal{L}\subseteq\{0,1\}^{*}$ iff, for all $w\in\mathcal{L}$, [...] $C_{\left\lvert w\right\rvert}(w)=1\iff w\in\mathcal{L}$.
```

> [!notation]
> - $A$ — a language: a set of bitstrings.
> - $z$ — a bitstring, an input to a circuit.

## Remarks

The source writes the input length as `n`, a language as `\mathcal{L}` and an input string as `w`; this note writes them as $N$, $A$ and $z$, because $n$ is the wiki's number of training examples, $\mathcal{L}$ is its training objective and $w$ is a weight. The definition is the non-uniform one: a circuit family may decide an undecidable language, because nothing requires the circuit for length $N$ to be computable from $N$ ([[merrill2022saturated]], Section 4).

The source's prose quantifies over $w\in\mathcal{L}$ only, while its displayed formula states $C_{|w|}(w)=1\iff w\in\mathcal{L}$ for a free $w$. This note follows the displayed formula, which is the standard definition and the one that makes a family recognize a language: it has to reject the strings outside $A$ as well as accept those inside it.
