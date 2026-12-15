---
type: result
summary: "Any cache-restricted transformer solving permutation pointer chasing has depth at least the maximum of ceil((k-1)/s) and ceil(log2 M/(J m q))."
rigor: proved
kind: proposition
provenance: published
source: "[[wang2026cache]]"
locator: "Proposition 4.4"
assumes: ["[[Cache-restricted transformer]]", "[[Permutation pointer chasing]]", "[[At least four times as many tokens as hops]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
supports: ["[[The depth of pointer chasing is the product of cache reachability and bandwidth]]"]
about: ["[[Depth and precision in attention]]"]
review: draft
---

Let an $(L,J,m,q,s)$-[[Cache-restricted transformer]] solve [[Permutation pointer chasing]] $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ correctly on all inputs, with $M\geq 4k$. Then
$$L\geq\max\left(\left\lceil\frac{k-1}{s}\right\rceil,\;\left\lceil\frac{\log_2 M}{J m q}\right\rceil\right)\geq\max\left(\left\lceil\frac{k}{s}\right\rceil-1,\;\left\lceil\frac{\log_2 M}{J m q}\right\rceil\right).$$
The two terms are the cache-reachability bound and the output-bandwidth bound; the proposition holds unconditionally, without the locality restriction on the cache controller. The source writes the number of tokens `n`, the number of heads `H`, the width `m`, the precision `p` and the cache size `s`; this note writes $M$, $J$, $m$, $q$ and $s$.

```quote
Any $(L,H,m,p,s)$-Cache-Transformer solving $\mathrm{PC}_{n,k}$ correctly on all inputs with $n\geq 4k$ satisfies $$L\;\geq\;\max\!\left(\left\lceil\frac{k-1}{s}\right\rceil,\;\left\lceil\frac{\log_{2}n}{Hmp}\right\rceil\right)\;\geq\;\max\!\left(\lceil k/s\rceil-1,\;\left\lceil\frac{\log_{2}n}{Hmp}\right\rceil\right).$$
```

> [!notation]
> - $J$, $q$, $s$ — the head count, number of precision bits and cache size of [[Cache-restricted transformer]]; the source writes the head count `H` and the precision `p`.
> - $M$ — the number of tokens of [[Permutation pointer chasing]]; the source writes it `n`.

## Proof

The source proves the proposition in Section 4.3 from Lemma 4.1 (reachability) and Lemma 4.2 (distinguishability). The cache-reachability term follows because a correct algorithm must access the $k$ distinct chain positions $z_0,\dots,z_{k-1}$ along a permutation whose orbit of $1$ is longer than $k$, while a cache of size $s$ per layer gives the final query state functional dependence on at most $1+Ls$ positions; hence $1+Ls\geq k$ and $L\geq\lceil(k-1)/s\rceil$. The output-bandwidth term follows because the final query state must distinguish the $M$ possible values of $z_k$, so it takes at least $M$ values, while from the fixed initial state the state after $L$ layers can take at most $2^{L J m q}$ values because each of the $J$ attention outputs per layer has at most $2^{m q}$ values; hence $2^{L J m q}\geq M$ and $L\geq\lceil\log_2 M/(J m q)\rceil$.

## Remarks

- The proposition proves only the maximum of the two bounds, not their product. Conjecture 3.1 of the source asserts that in the cache regime of [[Cache size at most a quarter of the square root of the domain]] the two factors multiply; the paper calls this max-bound partial evidence for that conjecture.
- The cache-reachability term does not need the locality restriction: it follows from the support-size bound of Lemma 4.1 alone. The output-bandwidth term uses the finite-precision state and does not need locality either.
- The notation $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ here is permutation pointer chasing over $M$ tokens, not the layered pointer chasing $\mathrm{PC}_{k,M}$ of [[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]].
- The bound is representational, not about training: it holds for every setting of the weights.
