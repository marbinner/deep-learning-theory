---
type: result
summary: "A single-head cache-restricted transformer solves permutation pointer chasing in O(min(k, ceil(k/s) ceil(log2(2s))) ceil(log2 M/(m q))) layers."
rigor: proved
kind: theorem
provenance: published
source: "[[wang2026cache]]"
locator: "Theorem 3.2"
assumes: ["[[Cache-restricted transformer]]", "[[Permutation pointer chasing]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
supports: ["[[The depth of pointer chasing is the product of cache reachability and bandwidth]]"]
about: ["[[Depth and precision in attention]]"]
review: draft
---

For any $M,k,s$ with $1\leq s\leq M$, there exists a single-head $(L,1,m,q,s)$-[[Cache-restricted transformer]] solving [[Permutation pointer chasing]] $\mathrm{PC}^{\mathrm{perm}}_{M,k}$ with
$$L=O\left(\min\left(k,\;\left\lceil\frac{k}{s}\right\rceil\cdot\left\lceil\log_2(2s)\right\rceil\right)\cdot\left\lceil\frac{\log_2 M}{m q}\right\rceil\right).$$
The construction is realized by a locality-respecting controller; the bound interpolates between the serial cost $O(k\lceil\log_2 M/(m q)\rceil)$ and windowed pointer doubling. The source writes the number of tokens `n`, width `m`, precision `p` and cache size `s`; this note writes $M$ and $q$ for the first and third, keeping $m$ and $s$.

```quote
Theorem 3.2 (Matching upper bound) . For any $n,k,s$ with $1\leq s\leq n$, there exists a single-head $(L,1,m,p,s)$-Cache-Transformer solving $\mathrm{PC}_{n,k}$ with $$L\;=\;O\!\left(\min\bigl(k,\,\lceil k/s\rceil\cdot\lceil\log_{2}(2s)\rceil\bigr)\cdot\lceil\log_{2}n/(mp)\rceil\right).$$ (We use $\lceil\log_{2}(2s)\rceil\geq 1$ to ensure the bound is non-vacuous at $s=1$, where the $\min$ degenerates to the serial cost $O(k\cdot\lceil\log_{2}n/(mp)\rceil)$.)
```

> [!notation]
> - $M$ — the number of tokens of [[Permutation pointer chasing]]; the source writes it `n`.
> - $s$ — the maximum number of cached tokens per layer.
> - $q$ — the number of bits per coordinate; the source writes it `p`, and the wiki reserves $p$ for trainable parameters.

## Proof

The source sketches the construction in Section 4.5 from two algorithms held in explicit weights. The serial strategy uses $k$ outer layers, one per hop: the query token's slot encodes the current chain position, keys encode token identities, values encode images $\gamma(i)$, and one content-based lookup advances the query to the next position; encoding and decoding an $M$-ary pointer in $m$ dimensions of $q$-bit coordinates takes $O(\lceil\log_2 M/(m q)\rceil)$ sub-layers, giving $O(k\lceil\log_2 M/(m q)\rceil)$ layers. Windowed pointer doubling partitions the chain into $\lceil k/s\rceil$ windows of $s$ hops and applies pointer doubling inside each window, using $\lceil\log_2 s\rceil$ stages per window as Section 4.5 states (the theorem statement writes $\lceil\log_2(2s)\rceil$, differing by at most one stage), at $O(\lceil\log_2 M/(m q)\rceil)$ layers per stage, giving $O(\lceil k/s\rceil\lceil\log_2 s\rceil\lceil\log_2 M/(m q)\rceil)$ layers; the theorem states the bound with $\lceil\log_2(2s)\rceil$. Taking the smaller bound gives the theorem.

## Remarks

- The upper bound almost matches the conjectured product lower bound of [[The depth of pointer chasing is the product of cache reachability and bandwidth]]: the ratio is $O(J\log s)$ when $s$ is the cache size and $J$ the head count, which vanishes at $s=O(1)$ and $J=1$. In the source's words the $O(J\log s)$ gap is attributable to the $\log_2(2s)$ factor of windowed doubling.
- The bound holds for every $1\leq s\leq M$ and every $M,k$ considered, without any restriction on the cache size proportion or the locality of the controller; the source's Remark 4.7 says the construction is locality-respecting.
- The construction is explicit weights, not a training result. The source's experiments hardcode the serial strategy and simulate windowed doubling without training on the 16-token task, and observe the predicted tradeoff between cache size and depth.
- The theorem's bound is stated with the single-head class $J=1$; the source's comparison to the conjecture keeps the factor $J$ in the lower bound.
