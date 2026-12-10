---
type: assumption
summary: The target is a function on sets that does not change when the elements of the set are permuted.
axis: target
source: "[[zaheer2017deep]]"
locator: "Property 1"
review: draft
---

The target is a function on sets whose output does not change when the elements of the set are permuted: for every permutation of the elements, the value of the function is the same.

```quote
A function $f:2^{\mathfrak{X}}\to\mathcal{Y}$ acting on sets must be permutation invariant to the order of objects in the set, i.e. for any permutation $\pi:f(\{x_{1},\ldots,x_{M}\})=f(\{x_{\pi(1)},\ldots,x_{\pi(M)}\})$.
```

## Remarks

- The condition says nothing about continuity, about the size of the set, or about the universe its elements come from; each of those is a separate condition on another part of the setup.
- A function that is permutation invariant is a function of the multiset of its arguments. The source's `M` is the number of elements and its `x` an element of the set; this wiki counts the elements of a set with the letter N and writes an element as s, in the notes that need either.
