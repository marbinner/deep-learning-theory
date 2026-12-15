---
type: definition
kind: object
summary: "The task of following k steps of a permutation on M tokens, given each token's image and a query token, and outputting the k-th iterate of 1."
axis: [data, target]
source: "[[wang2026cache]]"
locator: "Definition 2.4"
review: draft
---

**Permutation pointer chasing** $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ is the task whose input is a permutation $\gamma$ of $[M]=\{1,\dots,M\}$, encoded as $M$ tokens at positions $1,\dots,M$ with the token at position $i$ holding the pair $(i,\gamma(i))$, together with a query token at position $0$ (so there are $M+1$ positions in all). The chain is $z_0=1$ and $z_{t+1}=\gamma(z_t)$ for $t\geq 0$, and the output is $z_k=\gamma^k(1)$. Unless stated otherwise, $M\geq 4k$. The source writes the task `PC_{n,k}`, the permutation `pi`, and the number of tokens `n`; this note writes them $\mathrm{PC}^{\mathrm{perm}}_{M,k}$, $\gamma$ and $M$, because the wiki reserves $n$ for the number of training examples and uses $\pi$ for the circle constant. This task is distinct from the layered pointer chasing $\mathrm{PC}_{k,M}$ of [[xie2026expressivity]], where the input is a layered graph over a domain of size $M$.

```quote
Input: a permutation $\pi:[n]\to[n]$ (where $[n]=\{1,2,\dots,n\}$), encoded as $n$ input tokens at positions $1,\dots,n$ (token at position $i$ holds the pair $(i,\pi(i))$), plus a query token at a separate position indexed $0$ (so the total number of token positions is $n+1$, indexed $\{0,1,\dots,n\}$; the query position $0$ is not in $\pi$’s domain). The chain is defined by $z_{0}:=1$ and $z_{t+1}:=\pi(z_{t})$ for $t\geq 0$, so $z_{t}\in[n]$ for all $t$. Output: $z_{k}=\pi^{k}(1)$. Unless stated, we assume $n\geq 4k$.
```

> [!notation]
> - $M$ — the number of tokens of the input, which is also the size of the permutation's domain; the source writes it `n`, and the wiki reserves $n$ for training examples.
> - $\gamma$ — the input permutation of $[M]$, whose token at position $i$ holds the pair $(i,\gamma(i))$; the source writes it `pi`.
> - $z_t$ — the chain position after $t$ hops, with $z_0=1$ and $z_{t+1}=\gamma(z_t)$.
> - $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ — the permutation pointer-chasing task; the source writes `PC_{n,k}`.
> - $s$ — the maximum number of token positions in the shared cache at each layer; the source writes it `s`.
> - $T$ — the number of stages in the random-cache analysis of Section 3.3.

## Remarks

- The query token sits at position $0$, outside $\gamma$'s domain $[M]$; the output $z_k$ lies in $[M]$ and takes at most $M$ distinct values as $\gamma$ varies.
- The condition $M\geq 4k$ is part of the definition's standing assumption; it is stated in Proposition 4.4 and Conjecture 3.1, while Theorem 3.2 is stated for any $M,k,s$ with $1\leq s\leq M$ and Theorems 3.8–3.9 with $M\geq T+1$; the source's Remark 4.20 notes that in the dense regime $M=O(k)$ only the unconditional max-bound of Proposition 4.4 applies.
- In the source paper the task is a stylized model of multi-hop reasoning under KV-cache compression.
