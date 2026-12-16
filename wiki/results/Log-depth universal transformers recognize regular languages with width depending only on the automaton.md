---
type: result
summary: For every regular language, a causally masked (0,8,9)-universal transformer whose widths depend only on the automaton recognizes it when unrolled ceil(log2 N) times on strings of length N.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2025little]]"
locator: "Theorem 1"
assumes: ["[[Universal transformer (definition)]]", "[[Saturated transformer (definition)]]", "[[Masked pre-norm]]", "[[Causal attention mask]]", "[[Beginning-of-sequence token without positional encodings]]", "[[Logarithmic-precision arithmetic]]", "[[Logarithmic depth in the input length]]", "[[Formal-language recognition task]]"]
independent-of: [initialization, objective, algorithm]
uses: ["[[p-precise operation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

Let $\mathcal{A}$ be a regular language over an alphabet $\Gamma$, recognized by a nondeterministic or deterministic finite automaton with state set $Q$, and let $\$$ be an end marker not in $\Gamma$. Then there exists a causally masked $(0,8,9)$-[[Universal transformer (definition)|universal transformer]] with

- model dimension $m = O(\lvert Q\rvert^2)$ and feedforward width $m_{\mathrm{ff}} = O(2^{\lvert Q\rvert^4})$ if the automaton is nondeterministic, or
- model dimension $m = O(\lvert Q\rvert\log\lvert Q\rvert)$ and feedforward width $m_{\mathrm{ff}} = O(2^{\lvert Q\rvert^2\log^2\lvert Q\rvert})$ if it is deterministic,

that recognizes whether a string $z$ belongs to $\mathcal{A}$ when unrolled to $\lceil\log_2\lvert z\rvert\rceil$ layers on the input $z\$$. The transformer uses [[Saturated transformer (definition)|averaging-hard attention]], [[Masked pre-norm|masked pre-norm]], no positional encodings except a [[Beginning-of-sequence token without positional encodings|beginning-of-sequence token]], and [[Logarithmic-precision arithmetic|$q$-precise arithmetic]] with $q = c\log N$ (Theorem 1 and Section 2).

```quote
Regular language recognition can be framed as multiplying a sequence of elements in the automaton’s transition monoid [Myhill, 1957, Thérien, 1981]. It thus suffices to show how $n$ elements in a finite monoid can be multiplied with $\Theta(\log n)$ depth.
[...]
To represent a nondeterministic monoid element $Q\to Q$, which is defined by a matrix in $\{0,1\}^{\lvert Q\rvert\times\lvert Q\rvert}$, we must store $s_{\text{NFA}}=\lvert Q\rvert^{2}$ bits. For a deterministic monoid element, we can reduce this to $s_{\text{DFA}}=\lvert Q\rvert\log\lvert Q\rvert$ by storing the index of the unique $1$ in each row of the matrix. The model size is then $m=\mathrm{O}(s)$, which gives:
[...]
The feedforward network stores a lookup table enumerating all possible values of $s^{2}$ bits, returning $s$ bits in each case. This can be represented as long as $m=\mathrm{O}(s)$ and $w=\mathrm{O}(2^{s^{2}})$, which gives:
```

> [!notation]
> - $\mathcal{A}$ — the regular language recognized by the transformer.
> - $\Gamma$ — the input alphabet of the language.
> - $Q$ — the finite set of states of the automaton recognizing $\mathcal{A}$.
> - $N$ — the input length; the source writes it `n` and the string length as `|w|`.
> - $z$ — the input string over $\Gamma$ followed by the end marker.
> - $m_{\mathrm{ff}}$ — the feedforward width of the transformer; the source writes it `w`.
> - $q$ — the bit precision of the arithmetic; the source writes it `p`.
> - $c$ — the constant such that $q = c\log_2 N$.

## Proof

The source proves Theorem 1 in Appendix C. It frames regular language recognition as multiplying the transition-monoid elements of the symbols, builds a binary tree over the input tokens in the residual stream using masked pre-norm, and has each of the $\lceil\log_2\lvert z\rvert\rceil$ tree levels multiply two adjacent monoid elements in $8$ repeated layers, followed by $9$ final layers (Appendix C). Nondeterministic monoid elements need $\lvert Q\rvert^2$ bits and deterministic ones $\lvert Q\rvert\log\lvert Q\rvert$ bits; storing them gives the two model dimensions, and the lookup table for multiplication gives the feedforward widths of order $2^{s^2}$ for $s = \lvert Q\rvert^2$ or $\lvert Q\rvert\log\lvert Q\rvert$ (Appendix C).

## Remarks

- The width depends only on the automaton, not on the input length: the same parameters are reused at every unrolling depth, and only the number of repeated blocks changes with the string length (Theorem 1 and Section 1).
- The source notes that its construction is fully uniform across layers and does not require special positional encodings, allowing layer-norm and residual connections (Section 1). Without uniformity across layers, a shallower family of $4\lceil\log_2 N\rceil+5$ layers follows (Corollary 1.1).
- Turning the bound around, a fixed-depth transformer of depth $d$ can recognize regular languages on strings of length at most $2^{(d-9)/4}+1$ (Corollary 1.2).
