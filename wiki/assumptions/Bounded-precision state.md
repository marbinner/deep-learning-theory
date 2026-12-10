---
type: assumption
summary: The value of each cell of the network is representable in a number of bits logarithmic in the input length.
axis: architecture
source: "[[merrill2019sequential]]"
locator: "Section 2, constraint 2"
review: draft
---

On a sequence, the value of each cell in the network is representable by a number of bits logarithmic in the input length. The network therefore has bounded precision, and its state cannot encode an arbitrarily fine-grained real number.

```quote
Bounded precision: The value of each cell in the network is representable by $O(\log n)$ bits on sequences of length $n$.
```


## Remarks

The source uses the letter `n` for the input length in this section; the wiki reserves $n$ for the number of training examples. The bound is part of the asymptotic definition of acceptance: the number of bits may grow with the input length, but only logarithmically. The source notes that this rules out the fractal, infinite-precision representations on which the classical Turing-completeness construction relies (Section 2).
