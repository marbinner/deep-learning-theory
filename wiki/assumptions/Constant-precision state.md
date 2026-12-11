---
type: assumption
summary: The state and the arithmetic of the construction hold a fixed number of bits that does not grow with the input.
axis: architecture
source: "[[saunshi2025]]"
locator: "Section 5.1"
implies: ["[[Bounded-precision state]]"]
review: draft
---

The construction of [[saunshi2025]] runs on fixed-point numbers of a constant precision $s$: the parameters of the transformer are fixed-point numbers of $s$ bits, and every binary operation of the forward pass rounds to the closest representable number. The number of bits is a constant that does not grow with the input, and the source names it constant-precision.

```quote
In this paper we assume the transformer is of finite precision. More specifically, we follow the setting in Li et al. (2024) and use the shorthand $\mathbb{F}_{s}\triangleq\{c\cdot k\cdot 2^{-s}\mid c\in\{-1,1\},0\leq k\leq 2^{2s}-1,k\in\mathbb{N}\}$ to denote fixed-point numbers of constant precision $s$ [...] We assume that (1). all the parameters of the transformer are in $\mathbb{F}_{s}$ and (2). correct rounding is performed after every binary operation in the forward pass of the transformer.
```

> [!notation]
> - $s$ — the number of bits of the fixed-point arithmetic of the transformer; the source writes it `s`.

## Remarks

- A constant number of bits satisfies the bound of [[Bounded-precision state]], which allows a number of bits that grows logarithmically with the input length, so this condition `implies` it; the two are not the same statement. The two sources phrase their conditions differently: [[Bounded-precision state]] says each cell of the state is representable by $O(\log n)$ bits on sequences of length $n$ ([[merrill2019sequential]], Section 2), while the source of this note models the arithmetic itself with fixed-point numbers rounded after every operation ([[saunshi2025]], Section 5.1, following [[li2024chain]]).
- [[li2024chain]] records that rounding after every operation is what separates its constant-precision bounds from the earlier constant-depth circuit bounds, which round once at the end (Section 3.3); the source of this note follows that setting.
- The group composition of [[A looped transformer composes n group elements in logarithmic depth]] is stated under this condition: Theorem 5.1 of the source says the transformer that composes the group elements is constant-precision, and its construction embeds the group elements as sign vectors whose length is logarithmic in the number of group elements, with the number of bits fixed while the number of elements grows.