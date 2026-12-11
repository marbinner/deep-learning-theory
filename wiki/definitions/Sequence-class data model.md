---
type: definition
kind: object
summary: A distribution over token sequences in which each next token fixes a sequence class, the context tokens are drawn from that class, and a context token is distinct when it occurs with one next token and common when it occurs with several.
axis: [data, target]
source: "[[tian2023scan]]"
locator: "Section 3.2"
review: draft
---

A **sequence-class data model** is a distribution over sequences of tokens in which every sequence belongs to one of finitely many classes. The class of a next token $y$ is fixed by $y$ and by the query token that precedes it, which the model determines from $y$, and it gives every context token $c$ a conditional probability $\mathbb{P}(c \mid y)$. A sequence of length $T$ is drawn by setting its last token, the query token, to the query token that $y$ determines, setting the token that follows it to $y$, and drawing each of the $T-1$ context tokens from $\mathbb{P}(\cdot \mid y)$.

A context token $c$ is **distinct** when $\mathbb{P}(c \mid y)>0$ for exactly one next token, and **common** when it is positive for more than one. Two classes overlap when a context token is common to them.

```quote
We regard the input data as a mixture of multiple sequence classes. Each sequence class is characterized by a triple $s_{m,n}:=(\mathbb{P}(l|m,n),m,n)$. To generate a sequence instance from the class, we first set $x_{T}=m$ and $x_{T+1}=n$, and then generate the contextual tokens with conditional probability $\mathbb{P}(l|m,n)$. [...] In this work, we consider the case that given a next token $x_{T+1}=n$, the corresponding sequence always ends with a specific query token $x_{T}=m=:\psi(n)$. [...] Let $\Omega(l):=\{n:\mathbb{P}(l|n)>0\}$ be the subset of next tokens that co-occur with contextual token $l$. We now can identify two kinds of tokens: the distinct token $l$ which has $|\Omega(l)|=1$ and the common token $l$ with $|\Omega(l)|>1$.
```

> [!notation]
> - $c$ — a context token: a token of the context other than the query token.
> - $T$ — the length of the sequence: its number of tokens.

## Remarks

- The source writes the next token as $x_{T+1}=n$, the query token as $x_{T}=m$ and a context token as $l$; here the next token is the wiki's label $y$, the context token is $c$, and the vocabulary is not given a letter.
- The class fixes the query token, so the class can be indexed by the next token alone; the source notes that when the query token determines the next token by itself the class is trivial.